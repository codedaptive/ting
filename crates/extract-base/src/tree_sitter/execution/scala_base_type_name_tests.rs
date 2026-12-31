// codechi:test zit
//! Sibling tests for `scala_base_type_name` (f2b04c92 tree-sitter.ts:235-265, scalaBaseTypeName 242) on native Scala
//! parses.

use super::scala_base_type_name;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "class A extends Monoid[Int] with cats.Functor with Base\nval x = new Foo { def m = 1 }\n";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn base(kind: &str, text: &str) -> Option<String> {
    let mut answer = None;
    with_syntax("scala", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the node");
        answer = Some(scala_base_type_name(Some(node), &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:245-247: a type identifier names itself.
#[test]
fn a_type_identifier_names_itself() {
    assert_eq!(base("type_identifier", "Base").as_deref(), Some("Base"));
}

// tree-sitter.ts:248-250: `Monoid[Int]` is named by its base, `Monoid`.
#[test]
fn a_generic_type_is_named_by_its_base() {
    assert_eq!(base("generic_type", "Monoid[Int]").as_deref(), Some("Monoid"));
}

// tree-sitter.ts:251-258: a qualified `cats.Functor` is named by its last segment.
#[test]
fn a_qualified_type_is_named_by_its_last_segment() {
    assert_eq!(base("stable_type_identifier", "cats.Functor").as_deref(), Some("Functor"));
}

// tree-sitter.ts:259-262: any other node is named by its first direct `type_identifier` child.
#[test]
fn another_node_is_named_by_its_first_type_identifier_child() {
    assert_eq!(base("instance_expression", "new Foo { def m = 1 }").as_deref(), Some("Foo"));
}

// tree-sitter.ts:259-262: a node with no `type_identifier` child, such as an anonymous instance's body, names nothing.
#[test]
fn a_node_naming_no_type_gives_none() {
    assert_eq!(base("template_body", "{ def m = 1 }"), None);
}

// tree-sitter.ts:243: no node gives none.
#[test]
fn no_node_gives_none() {
    assert_eq!(scala_base_type_name(None, &WalkSource::utf8(SOURCE)), None);
}
