// codechi:test zit
//! Sibling tests for `supertype_name` (f2b04c92 tree-sitter.ts:216-233, supertypeName 227) on native Java and
//! TypeScript supertype clauses.

use super::supertype_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const JAVA: &str = "class A extends a.Base<Integer> implements Store<String>, I {} class B extends x.Plain {}";
const TS: &str = "class C implements ns.Other<number>, J {}";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text, source))
}

fn name_of(grammar: &str, source: &str, kind: &str, text: &str) -> String {
    let mut answer = None;
    with_syntax(grammar, source, |root| {
        let node = find_text(root, kind, text, source).expect("the fixture writes the supertype");
        answer = Some(supertype_name(node, &WalkSource::utf8(source)));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:217-219, 228-231: `implements Store<String>` names `Store`, without its type arguments.
#[test]
fn a_generic_supertype_is_named_without_its_arguments() {
    assert_eq!(name_of("java", JAVA, "generic_type", "Store<String>"), "Store");
}

// tree-sitter.ts:219-220, 228-231: a qualified generic base keeps its whole qualified name, `a.Base`.
#[test]
fn a_qualified_generic_supertype_keeps_its_qualified_name() {
    assert_eq!(name_of("java", JAVA, "generic_type", "a.Base<Integer>"), "a.Base");
}

// tree-sitter.ts:220, 228-231: TypeScript's `implements ns.Other<number>` names `ns.Other`.
#[test]
fn a_typescript_generic_supertype_is_named_by_its_name() {
    assert_eq!(name_of("typescript", TS, "generic_type", "ns.Other<number>"), "ns.Other");
}

// tree-sitter.ts:224, 232: any other node is its own text.
#[test]
fn a_non_generic_supertype_is_its_own_text() {
    assert_eq!(name_of("java", JAVA, "type_identifier", "I"), "I");
    assert_eq!(name_of("java", JAVA, "scoped_type_identifier", "x.Plain"), "x.Plain");
    assert_eq!(name_of("typescript", TS, "type_identifier", "J"), "J");
}
