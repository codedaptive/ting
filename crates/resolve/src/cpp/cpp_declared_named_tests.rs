// codechi:test rit
//! `cpp_declared_named`: the visible C/C++ type declared under one qualified name.

use super::cpp_base_memo::CppBaseMemo;
use super::cpp_declared_named::cpp_declared_named;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_lookup::CppLookup;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn not_hidden(n: &Node) -> bool {
    n.file_path != "hidden.h"
}

fn found(qualified: &str, ctx: &MemoryContext) -> Option<Option<String>> {
    let (bases, includers, imports) = (CppBaseMemo::default(), CppIncluderMemo::default(), JsImportResolver::new());
    let lookup =
        CppLookup { ctx, bases: &bases, includers: &includers, imports: &imports, file: "a.h", line: 10, visible: &not_hidden };
    cpp_declared_named(qualified, &lookup).map(|n| n.map(|n| n.id))
}

#[test]
fn zut_one_visible_type_is_the_answer() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("type", NodeKind::Struct, "T", "ns::T", "b.h", Language::Cpp, 1));
    ctx.add_node(node("other_scope", NodeKind::Struct, "T", "T", "b.h", Language::Cpp, 2));
    assert_eq!(found("ns::T", &ctx), Some(Some("type".into())));
}

#[test]
fn zut_no_visible_type_goes_on() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("hidden", NodeKind::Struct, "T", "ns::T", "hidden.h", Language::Cpp, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "ns::T", "a.h", Language::Cpp, 2));
    assert_eq!(found("ns::T", &ctx), None);
}

#[test]
fn zut_several_visible_in_other_files_picks_the_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("b", NodeKind::Struct, "T", "T", "b.h", Language::C, 1));
    ctx.add_node(node("c", NodeKind::Struct, "T", "T", "c.h", Language::C, 1));
    assert_eq!(found("T", &ctx), Some(Some("b".into())));
}
