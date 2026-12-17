// codechi:test rit
//! `declaration_node`: which of one qualified name's declarations code at a line means (fork `declarationNode`,
//! cpp-supertypes.ts:398-415). No file includes another here; what an includer decides is the integration tests'.

use super::cpp_base_memo::CppBaseMemo;
use super::cpp_includer_memo::CppIncluderMemo;
use super::cpp_lookup::CppLookup;
use super::declaration_node::declaration_node;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn decl(id: &str, kind: NodeKind, file: &str, line: u32) -> Node {
    node(id, kind, "T", "T", file, Language::C, line)
}

fn chosen(all: &[Node], line: u32) -> Option<String> {
    let (ctx, bases, includers, imports) =
        (MemoryContext::default(), CppBaseMemo::default(), CppIncluderMemo::default(), JsImportResolver::new());
    let visible = |n: &Node| n.file_path != "hidden.c";
    let lookup =
        CppLookup { ctx: &ctx, bases: &bases, includers: &includers, imports: &imports, file: "a.h", line, visible: &visible };
    declaration_node(all, &lookup).map(|n| n.id)
}

#[test]
fn zut_single_declaration_is_the_answer() {
    assert_eq!(chosen(&[decl("only", NodeKind::Struct, "b.h", 1)], 5).as_deref(), Some("only"));
}

#[test]
fn zut_nearest_above_in_own_file_even_if_alias() {
    let all = [
        decl("alias", NodeKind::TypeAlias, "a.h", 10),
        decl("below", NodeKind::Struct, "a.h", 50),
    ];
    assert_eq!(chosen(&all, 20).as_deref(), Some("alias"));
    assert_eq!(chosen(&all, 60).as_deref(), Some("below"));
}

#[test]
fn zut_own_file_below_prefers_definition() {
    let all = [
        decl("alias", NodeKind::TypeAlias, "a.h", 10),
        decl("def", NodeKind::Struct, "a.h", 20),
        decl("elsewhere", NodeKind::Struct, "b.h", 1),
    ];
    assert_eq!(chosen(&all, 5).as_deref(), Some("def"));
}

#[test]
fn zut_seen_in_one_other_file_is_picked() {
    let all = [
        decl("alias", NodeKind::TypeAlias, "b.h", 1),
        decl("def", NodeKind::Struct, "b.h", 2),
        decl("hidden", NodeKind::Struct, "hidden.c", 1),
    ];
    assert_eq!(chosen(&all, 5).as_deref(), Some("def"));
}

#[test]
fn zut_seen_in_several_other_files_picks_the_first() {
    let all = [decl("b", NodeKind::Struct, "b.h", 1), decl("c", NodeKind::Struct, "c.h", 1)];
    assert_eq!(chosen(&all, 5).as_deref(), Some("b"));
}

#[test]
fn zut_alias_defined_in_a_file_not_including_it_is_the_alias() {
    let all = [
        decl("alias", NodeKind::TypeAlias, "a.h", 1),
        decl("def", NodeKind::Struct, "hidden.c", 1),
    ];
    assert_eq!(chosen(&all, 5).as_deref(), Some("alias"));
}
