// codechi:test zit
//! Sibling tests for `is_unresolved_ts_js_chain` (f2b04c92 tree-sitter.ts:617-629, isUnresolvedTsJsChain 623) on
//! native TypeScript parses.

use super::is_unresolved_ts_js_chain;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "a.b.c.run(); window.App.init(); this.a.b.run(); a[0].c.run(); f().b.run(); x.run();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn unresolved(kind: &str, text: &str) -> bool {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the receiver");
        answer = Some(is_unresolved_ts_js_chain(node, &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:623-629: a member chain rooted at an identifier has no inferred property type.
#[test]
fn an_identifier_rooted_member_chain_is_unresolved() {
    assert!(unresolved("member_expression", "a.b.c"));
}

// tree-sitter.ts:625 (`member_expression`, `subscript_expression`): a subscript link continues the chain down.
#[test]
fn a_subscript_link_continues_the_chain_to_its_identifier_root() {
    assert!(unresolved("member_expression", "a[0].c"));
}

// tree-sitter.ts:628: `window` is the project-global escape and stays outside the guard.
#[test]
fn a_window_rooted_chain_is_not_unresolved() {
    assert!(!unresolved("member_expression", "window.App"));
}

// tree-sitter.ts:617-622, 628: a `this` chain has its own path; its root is no identifier.
#[test]
fn a_this_rooted_chain_is_not_unresolved() {
    assert!(!unresolved("member_expression", "this.a.b"));
}

// tree-sitter.ts:617-622, 628: a call-result receiver has its own path; its root is a call.
#[test]
fn a_call_rooted_chain_is_not_unresolved() {
    assert!(!unresolved("member_expression", "f().b"));
}

// tree-sitter.ts:624-628: a bare identifier other than `window` is its own root and counts as unresolved.
#[test]
fn a_bare_identifier_is_its_own_unresolved_root() {
    assert!(unresolved("identifier", "x"));
}
