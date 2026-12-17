// codechi:test rit
//! `match_cpp_declared_type`: C++ name lookup from a C or C++ holder and its no-edge cases. The expected answers
//! follow the fork's `matchCppDeclaredType`/`lookUpCppClass` (cpp-supertypes.ts:168-205, :263-334) and
//! `lookupUnqualified`/`memberOf` (cpp-type-aliases.ts:578-614). No file includes another here; what an includer
//! decides is the integration tests'.

use super::c_macro_rename_memo::CMacroRenameMemo;
use super::cpp_base_memo::CppBaseMemo;
use super::cpp_declared_memos::CppDeclaredMemos;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_macro_memo::CppMacroMemo;
use super::cpp_template_memo::CppTemplateMemo;
use super::cpp_using_memo::CppUsingMemo;
use super::match_cpp_declared_type::match_cpp_declared_type;
use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn cpp_ref(holder: &str, name: &str, file: &str, language: Language, line: u32) -> UnresolvedRef {
    uref(holder, name, EdgeKind::References.into(), file, language, line)
}

fn route(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<ResolvedRef> {
    let (templates, usings, bases) = (CppTemplateMemo::default(), CppUsingMemo::default(), CppBaseMemo::default());
    let (renames, includers, macros) = (CMacroRenameMemo::default(), CppIncluderMemo::default(), CppMacroMemo::default());
    let imports = JsImportResolver::new();
    let memos = CppDeclaredMemos {
        templates: &templates,
        usings: &usings,
        bases: &bases,
        renames: &renames,
        includers: &includers,
        macros: &macros,
        imports: &imports,
    };
    match_cpp_declared_type(r, ctx, &memos)
}

/// The route's answer: None no edge, else the target, confidence and strategy.
fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64, ResolvedBy)> {
    route(ctx, r).map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by))
}

fn decided(id: &str) -> Option<(String, f64, ResolvedBy)> {
    Some((id.into(), 0.9, ResolvedBy::QualifiedName))
}

fn linked(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<String> {
    ReferenceResolver::new(ctx).resolve_one(r).map(|edge| edge.target_node_id)
}

#[test]
fn zut_cpp_declared_nearest_above_changes_with_reference_line() {
    let mut ctx = MemoryContext::default();
    let file = "a.h";
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", file, Language::C, 1));
    ctx.add_node(node("early", NodeKind::TypeAlias, "T", "T", file, Language::C, 10));
    ctx.add_node(node("late", NodeKind::TypeAlias, "T", "T", file, Language::C, 30));
    for (line, expected) in [(40, "late"), (20, "early")] {
        assert_eq!(answer(&ctx, &cpp_ref("holder", "T", file, Language::C, line)), decided(expected));
    }
}

#[test]
fn zut_cpp_declared_own_file_above_beats_other_header() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("own", NodeKind::Struct, "T", "T", "a.h", Language::C, 10));
    ctx.add_node(node("other", NodeKind::Struct, "T", "T", "b.h", Language::C, 39));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 40)), decided("own"));
}

#[test]
fn zut_cpp_declared_inner_scope_beats_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Outer", "ns::Outer", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("inner", NodeKind::Struct, "Inner", "ns::Outer::Inner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("global", NodeKind::Struct, "Inner", "Inner", "a.hpp", Language::Cpp, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "Inner", "a.hpp", Language::Cpp, 4)), decided("inner"));
}

#[test]
fn zut_cpp_declared_self_is_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "node", "node", "a.h", Language::C, 1));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "node", "a.h", Language::C, 2)), None);
}

#[test]
fn zut_cpp_declared_function_is_not_a_type_candidate() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.h", Language::C, 2));
    let r = cpp_ref("holder", "T", "a.h", Language::C, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_unit_c_alias_with_other_file_definition_is_the_alias() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("definition", NodeKind::Struct, "T", "T", "b.h", Language::C, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 4)), decided("alias"));
}

/// The control: `Outer` has no bases, so `Outer::T` is what `Outer::Inner` names, over the global `T`.
#[test]
fn zut_cpp_declared_enclosing_class_without_base_decides() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("outer", NodeKind::Struct, "Outer", "Outer", "a.hpp", Language::Cpp, 4));
    ctx.add_node(node("outer_t", NodeKind::Struct, "T", "Outer::T", "a.hpp", Language::Cpp, 5));
    ctx.add_node(node("holder", NodeKind::Struct, "Inner", "Outer::Inner", "a.hpp", Language::Cpp, 6));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)), decided("outer_t"));
}

#[test]
fn zut_cpp_declared_template_parameter_names_no_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 2);
    holder.end_line = 4;
    ctx.add_node(holder);
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 5));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_cpp_declared_alias_uses_parent_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::TypeAlias, "Alias", "ns::Alias", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("parent", NodeKind::Enum, "T", "ns::T", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("nested", NodeKind::Struct, "T", "ns::Alias::T", "a.hpp", Language::Cpp, 1));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3)), decided("parent"));
}

#[test]
fn zut_cpp_declared_other_source_file_is_invisible() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("header", NodeKind::Struct, "T", "T", "a.h", Language::C, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.CPP", Language::C, 2));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)), decided("header"));
}

/// The only `T` is defined in another source file, which only a file including the holder's could see, and none does
/// (the fork's `definedByIncluder`, cpp-supertypes.ts:194-205).
#[test]
fn zut_unit_c_type_only_an_includer_could_see_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::Cpp, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.cc", Language::Cpp, 2));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::Cpp, 3)), None);
}

#[test]
fn zut_cpp_declared_c_sole_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("c_type", NodeKind::Struct, "T", "unrelated::T", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.c", Language::C, 2));
    assert_eq!(
        answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)),
        Some(("c_type".into(), 0.7, ResolvedBy::ExactMatch))
    );
}

#[test]
fn zut_cpp_declared_cpp_does_not_use_c_only_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "unrelated::T", "a.hpp", Language::Cpp, 2));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
    assert_eq!(linked(&ctx, &r), None);
}

#[test]
fn zut_unit_c_c_header_template_parameter_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.h", "template <typename T>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 2);
    holder.end_line = 4;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.h", Language::C, 5));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 3)), None);
}

#[test]
fn zut_unit_c_multiline_template_parameter_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T,\n          typename U,\n          typename V,\n          typename W,\n          typename X>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 6);
    holder.end_line = 8;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 9));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)), None);
}

#[test]
fn zut_unit_c_without_template_head_links_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "\n\n\n\n\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 6);
    holder.end_line = 8;
    ctx.add_node(holder);
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 9));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 7)).as_deref(), Some("global"));
}

#[test]
fn zut_unit_c_macro_rename_in_other_header_links_written_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", "#define T Real\n");
    ctx.add_file("a.h", "struct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 1));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.h", Language::C, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 1)), decided("written"));
}

#[test]
fn zut_unit_c_macro_rename_in_own_source_links_renamed_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.c", "#define T Real\nstruct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.c", Language::C, 3));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.c", Language::C, 4));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 2)), decided("renamed"));
}

#[test]
fn zut_unit_c_without_macro_rename_links_written_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.c", "\nstruct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.c", Language::C, 3));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.c", Language::C, 4));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 2)).as_deref(), Some("written"));
}

macro_rules! declared_scope_cases {
    ($( $case:ident: ($source:expr, $other:expr, [$($id:literal => ($kind:ident, $qualified:literal, $line:expr)),* $(,)?], $written:literal, $ref_line:expr, $expected:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $case() {
                let mut ctx = MemoryContext::default();
                ctx.add_file("a.hpp", $source);
                if let Some(text) = $other { ctx.add_file("other.hpp", text); }
                $(
                    let mut n = node($id, NodeKind::$kind, $qualified.rsplit("::").next().unwrap(), $qualified, "a.hpp", Language::Cpp, $line);
                    n.end_line = $line;
                    ctx.add_node(n);
                )*
                match stringify!($case) {
                    "zut_scope_r1_base" | "zut_scope_r1_base_shadows_namespace"
                    | "zut_scope_r2_outer" | "zut_scope_r2_global_after_base_miss" => {
                        ctx.record_supertype("holder", "base");
                    }
                    "zut_scope_r2_unknown_base" => ctx.record_unresolved_supertype("holder", "IReporter"),
                    "zut_scope_r3_enclosing_base" => ctx.record_supertype("outer", "base"),
                    "zut_scope_r4_base_member" => ctx.record_supertype("derived", "base"),
                    _ => {}
                }
                let found = answer(&ctx, &cpp_ref("holder", $written, "a.hpp", Language::Cpp, $ref_line));
                assert_eq!(found, $expected.map(|id: &str| (id.to_string(), 0.9, ResolvedBy::QualifiedName)), stringify!($case));
            }
        )+
    };
}

declared_scope_cases! {
    zut_scope_r1_base: ("struct Base { struct T {}; };\nstruct T {};\nstruct Child : public Base { T *p; };\n", None::<&str>, ["base" => (Struct, "Base", 1), "base_t" => (Struct, "Base::T", 1), "global" => (Struct, "T", 2), "holder" => (Struct, "Child", 3)], "T", 3, Some("base_t")),
    zut_scope_r2_outer: ("struct Base {};\nstruct Child : Base { String s; };\nclass String {};\n", None::<&str>, ["base" => (Struct, "ns::Base", 1), "holder" => (Struct, "ns::Child", 2), "target" => (Class, "ns::String", 3)], "String", 2, Some("target")),
    zut_scope_r2_unknown_base: ("struct Child : public IReporter { String s; };\nclass String {};\n", None::<&str>, ["holder" => (Struct, "ns::Child", 1), "target" => (Class, "ns::String", 2)], "String", 1, Some("target")),
    zut_scope_r2_global_after_base_miss: ("class Base {};\nclass Child : Base { T *p; };\nstruct T {};\n", None::<&str>, ["base" => (Class, "Base", 1), "holder" => (Class, "Child", 2), "global" => (Struct, "T", 3)], "T", 2, Some("global")),
    zut_scope_r3_enclosing_base: ("struct Base { struct T {}; };\nstruct T {};\nstruct Outer : Base {\nstruct Inner { T *p; };\n};\n", None::<&str>, ["base" => (Struct, "Base", 1), "base_t" => (Struct, "Base::T", 1), "global" => (Struct, "T", 2), "outer" => (Struct, "Outer", 3), "holder" => (Struct, "Outer::Inner", 4)], "T", 4, Some("base_t")),
    zut_scope_r1_base_shadows_namespace: ("class Base { struct T {}; };\nstruct T {};\nclass Child : Base { T *p; };\n", None::<&str>, ["base" => (Class, "ns::Base", 1), "base_t" => (Struct, "ns::Base::T", 1), "ns_t" => (Struct, "ns::T", 2), "holder" => (Class, "ns::Child", 3)], "T", 3, Some("base_t")),
    zut_scope_r4_global_qualified: ("struct Owner { ns::T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 1), "target" => (Struct, "ns::T", 2)], "ns::T", 1, Some("target")),
    zut_scope_r4_enum: ("struct AssertData { assertType::Enum e; };\nenum Enum {};\n", None::<&str>, ["holder" => (Struct, "doctest::AssertData", 1), "target" => (Enum, "doctest::assertType::Enum", 2)], "assertType::Enum", 1, Some("target")),
    zut_scope_r4_struct_over_variable: ("struct ContextOptions { detail::TestCase *p; };\nstruct TestCase {};\n", None::<&str>, ["holder" => (Struct, "doctest::ContextOptions", 1), "target" => (Struct, "doctest::detail::TestCase", 2), "decoy" => (Variable, "doctest::detail::TestCase", 2)], "detail::TestCase", 1, Some("target")),
    zut_scope_r4_base_member: ("struct Base { struct T {}; };\nstruct Derived : Base {};\nstruct Owner { Derived::T *p; };\n", None::<&str>, ["base" => (Struct, "Base", 1), "target" => (Struct, "Base::T", 1), "derived" => (Struct, "Derived", 2), "holder" => (Struct, "Owner", 3)], "Derived::T", 3, Some("target")),
    zut_scope_r4_nearest_alias: (&format!("{}using type = int;\n\nusing type = int;\n\n\n\nusing ticks_t = timer_large_integer::type;\n", "\n".repeat(3371)), None::<&str>, ["early" => (TypeAlias, "doctest::detail::timer_large_integer::type", 3372), "target" => (TypeAlias, "doctest::detail::timer_large_integer::type", 3374), "holder" => (TypeAlias, "doctest::detail::ticks_t", 3378)], "timer_large_integer::type", 3378, Some("target")),
    zut_scope_r5_template: ("template <typename T>\nstruct Box { T::type *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Box", 2), "decoy" => (Struct, "T::type", 3)], "T::type", 2, None::<&str>),
    zut_scope_r6_using_miss: ("using std::T;\nstruct Owner { T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "global" => (Struct, "T", 3)], "T", 2, None::<&str>),
    zut_scope_r6_using_hit: ("using lib::T;\nstruct Owner { T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "target" => (Struct, "lib::T", 3), "global" => (Struct, "T", 3)], "T", 2, Some("target")),
    zut_scope_r6_using_namespace: ("using namespace lib;\nstruct Owner { T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "target" => (Struct, "lib::T", 3)], "T", 2, Some("target")),
    zut_scope_r6_using_after: ("struct Owner { T *p; };\nusing namespace lib;\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 1), "target" => (Struct, "lib::T", 3), "global" => (Struct, "T", 3)], "T", 1, Some("global")),
    zut_scope_r6_alias_local: ("namespace L = lib;\nstruct Owner { L::T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "target" => (Struct, "lib::T", 3)], "L::T", 2, Some("target")),
    zut_scope_r6_alias_project: ("struct Owner { L::T *p; };\nstruct T {};\n", Some("namespace L = lib;\n"), ["holder" => (Struct, "Owner", 1), "target" => (Struct, "lib::T", 2)], "L::T", 1, Some("target")),
    zut_scope_r6_bom_space: ("using\u{feff}lib::T;\nstruct Owner { T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "target" => (Struct, "lib::T", 3), "global" => (Struct, "T", 3)], "T", 2, Some("target")),
    zut_scope_r6_nel_not_space: ("using\u{85}lib::T;\nstruct Owner { T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "Owner", 2), "target" => (Struct, "lib::T", 3), "global" => (Struct, "T", 3)], "T", 2, Some("global")),
    zut_scope_r6_global: ("struct Owner { ::T *p; };\nstruct T {};\n", None::<&str>, ["holder" => (Struct, "ns::Owner", 1), "nested" => (Struct, "ns::T", 2), "global" => (Struct, "T", 2)], "::T", 1, Some("global")),
}

/// The fork's C-only tail for a name of several segments (cpp-supertypes.ts:324-333): no scope declares `A::B`, and
/// the one visible C type whose qualified name ends with `::A::B` is taken at 0.7.
#[test]
fn zut_scope_c_tail_qualified() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("target", NodeKind::Struct, "B", "Outer::A::B", "a.h", Language::C, 2));
    ctx.add_node(node("decoy", NodeKind::Struct, "B", "Other::B", "a.h", Language::C, 3));
    assert_eq!(
        answer(&ctx, &cpp_ref("holder", "A::B", "a.h", Language::C, 3)),
        Some(("target".into(), 0.7, ResolvedBy::ExactMatch))
    );
}

#[test]
fn zut_unit_c_dollar_name_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "$T", "$T", "a.hpp", Language::Cpp, 2));
    assert_eq!(linked(&ctx, &cpp_ref("holder", "$T", "a.hpp", Language::Cpp, 3)), None);
}
