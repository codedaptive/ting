//! `match_cpp_declared_type`: C++ name lookup from a C or C++ holder and its no-edge cases. The expected answers
//! follow the fork's `matchCppDeclaredType`/`lookUpCppClass` (cpp-supertypes.ts:168-205, :263-334) and
//! `lookupUnqualified`/`memberOf` (cpp-type-aliases.ts:578-614). No file includes another here; what an includer
//! decides is the integration tests'.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_resolver::JsImportResolver;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_cpp_headers::{CMacroRenameMemo, CppIncluderMemo};
use resolve_cpp_macros::CppMacroMemo;
use resolve_cpp_templates::{CppBaseMemo, CppTemplateMemo};
use resolve_cpp_using::{CppDeclaredMemos, CppUsingMemo, match_cpp_declared_type};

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

fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, f64, ResolvedBy)> {
    route(ctx, r).map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by))
}

fn decided(id: &str) -> Option<(String, f64, ResolvedBy)> {
    Some((id.into(), 0.9, ResolvedBy::QualifiedName))
}

#[test]
fn cpp_declared_nearest_above_changes_with_reference_line() {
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
fn cpp_declared_inner_scope_beats_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Outer", "ns::Outer", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("inner", NodeKind::Struct, "Inner", "ns::Outer::Inner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("global", NodeKind::Struct, "Inner", "Inner", "a.hpp", Language::Cpp, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "Inner", "a.hpp", Language::Cpp, 4)), decided("inner"));
}

#[test]
fn cpp_declared_self_is_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "node", "node", "a.h", Language::C, 1));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "node", "a.h", Language::C, 2)), None);
}

#[test]
fn cpp_declared_template_parameter_names_no_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "template <typename T>\nstruct Box {\n  T *p;\n};\nstruct T {};\n");
    let mut holder = node("holder", NodeKind::Struct, "Box", "Box", "a.hpp", Language::Cpp, 2);
    holder.end_line = 4;
    ctx.add_node(holder);
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 5));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
}

#[test]
fn cpp_declared_other_source_file_is_invisible() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("header", NodeKind::Struct, "T", "T", "a.h", Language::C, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.CPP", Language::C, 2));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)), decided("header"));
}
