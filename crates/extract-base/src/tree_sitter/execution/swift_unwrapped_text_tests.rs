// codechi:test zit
//! Sibling tests for `swift_unwrapped_text` (e338c283 tree-sitter.ts:633-652, swiftUnwrappedText 638) on native
//! Swift parses; every line cited below is at e338c283.

use super::swift_unwrapped_text;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "func f() {\n    let e = !Settings.load().isOn()\n    \
                      let h = try! Foo.make().bar.baz()\n    API.Controller.query()\n}\n";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn unwrapped(kind: &str, text: &str) -> String {
    let mut answer = None;
    with_syntax("swift", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the node");
        answer = Some(swift_unwrapped_text(node, WalkSource::utf8(SOURCE)).to_string());
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:638-652: a prefix operator on a chain's head (`!Settings.load` before its call) is no part of
// the chain.
#[test]
fn a_prefix_operator_on_the_head_is_dropped() {
    assert_eq!(unwrapped("navigation_expression", "!Settings.load().isOn"), "Settings.load().isOn");
}

// tree-sitter.ts:641-649: `try!` before a chain is dropped, the chain's later links kept.
#[test]
fn a_try_on_the_chain_head_is_dropped() {
    assert_eq!(unwrapped("navigation_expression", "try! Foo.make().bar"), "Foo.make().bar");
}

// tree-sitter.ts:645-646: the walk descends a call's first child as well as a navigation's.
#[test]
fn the_walk_descends_through_a_call_to_the_wrapper() {
    assert_eq!(unwrapped("call_expression", "try! Foo.make().bar.baz()"), "Foo.make().bar.baz()");
}

// tree-sitter.ts:641-652: a wrapper met directly is dropped too.
#[test]
fn a_wrapper_node_reads_from_its_operand() {
    assert_eq!(unwrapped("prefix_expression", "!Settings.load"), "Settings.load");
}

// tree-sitter.ts:639, 651: an unwrapped path reads as written.
#[test]
fn an_unwrapped_path_reads_as_written() {
    assert_eq!(unwrapped("navigation_expression", "API.Controller"), "API.Controller");
}
