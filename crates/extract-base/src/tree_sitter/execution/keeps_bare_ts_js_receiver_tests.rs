// codechi:test zit
//! Sibling tests for `keeps_bare_ts_js_receiver` (f2b04c92 tree-sitter.ts:739-759, keepsBareTsJsReceiver 749) on
//! native TypeScript parses.

use super::keeps_bare_ts_js_receiver;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

const SOURCE: &str = "class A extends B { m() { super.m(); this.run(); this.a.b.go(); this.a[k].go(); \
                      (this).a.go(); this!.c.go(); } } \
                      window.go(); window.App.go(); globalThis.App.go(); foo.bar.go();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

fn keeps_bare(kind: &str, text: &str) -> bool {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the receiver");
        answer = Some(keeps_bare_ts_js_receiver(node, &WalkSource::utf8(SOURCE)));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:757: `this` and `super` collapse; the resolver reads the owner off the enclosing class.
#[test]
fn this_and_super_keep_the_bare_method() {
    assert!(keeps_bare("this", "this"));
    assert!(keeps_bare("super", "super"));
}

// tree-sitter.ts:751-757: a member chain rooted at `this` collapses.
#[test]
fn a_this_rooted_member_chain_keeps_the_bare_method() {
    assert!(keeps_bare("member_expression", "this.a.b"));
}

// tree-sitter.ts:753-754 (peelTsJsReceiver): parentheses and a non-null assertion over the root are looked through.
#[test]
fn a_wrapped_this_root_keeps_the_bare_method() {
    assert!(keeps_bare("member_expression", "(this).a"));
    assert!(keeps_bare("member_expression", "this!.c"));
}

// tree-sitter.ts:752: a subscript anywhere in the chain does not collapse, even under `this`.
#[test]
fn a_subscript_in_the_chain_does_not_keep_the_bare_method() {
    assert!(!keeps_bare("subscript_expression", "this.a[k]"));
}

// tree-sitter.ts:758: `window` and a chain rooted at it are the project-global escape.
#[test]
fn a_window_root_keeps_the_bare_method() {
    assert!(keeps_bare("identifier", "window"));
    assert!(keeps_bare("member_expression", "window.App"));
}

// tree-sitter.ts:758: only `window` escapes; `globalThis` and any other identifier root do not collapse.
#[test]
fn any_other_identifier_root_does_not_keep_the_bare_method() {
    assert!(!keeps_bare("member_expression", "globalThis.App"));
    assert!(!keeps_bare("member_expression", "foo.bar"));
}
