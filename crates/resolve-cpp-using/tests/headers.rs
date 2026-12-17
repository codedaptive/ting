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
fn unit_c_type_only_an_includer_could_see_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::Cpp, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.cc", Language::Cpp, 2));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::Cpp, 3)), None);
}

#[test]
fn cpp_declared_c_sole_tail_fallback() {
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
fn cpp_declared_cpp_does_not_use_c_only_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "unrelated::T", "a.hpp", Language::Cpp, 2));
    let r = cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3);
    assert_eq!(answer(&ctx, &r), None);
}

#[test]
fn unit_c_macro_rename_in_other_header_links_written_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.h", "#define T Real\n");
    ctx.add_file("a.h", "struct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.h", Language::C, 1));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.h", Language::C, 3));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 1)), decided("written"));
}

#[test]
fn unit_c_macro_rename_in_own_source_links_renamed_type() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.c", "#define T Real\nstruct Box { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Box", "Box", "a.c", Language::C, 2));
    ctx.add_node(node("written", NodeKind::Struct, "T", "T", "a.c", Language::C, 3));
    ctx.add_node(node("renamed", NodeKind::Struct, "Real", "Real", "a.c", Language::C, 4));
    assert_eq!(answer(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 2)), decided("renamed"));
}
