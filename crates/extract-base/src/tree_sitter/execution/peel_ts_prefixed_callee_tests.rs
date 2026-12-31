// codechi:test zit
//! Sibling tests for `peel_ts_prefixed_callee` (f2b04c92 tree-sitter.ts:641-658, peelTsPrefixedCallee 648) on native
//! TypeScript parses, where `await f<T>(x)` is a call whose callee is `await f` (#2586).

use super::peel_ts_prefixed_callee;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;

const SOURCE: &str = "await f<T>(x); !settings.get<boolean>('X'); void apiRequest<T>(); await /* c */ g<T>(y); h<T>();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The kind and text the callee of the call written as `call` peels to.
fn peeled_callee(call: &str) -> (String, String) {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, "call_expression", call).expect("the fixture writes the call");
        let callee = node.child_by_field_name("function").expect("the call has a callee");
        let inner = peel_ts_prefixed_callee(callee);
        answer = Some((inner.kind().to_string(), SOURCE[inner.byte_range()].to_string()));
    });
    answer.expect("the fixture parsed")
}

// tree-sitter.ts:641-658: `await f<T>(x)` calls `f`.
#[test]
fn an_await_on_a_generic_callee_peels_to_the_callee() {
    assert_eq!(peeled_callee("await f<T>(x)"), ("identifier".into(), "f".into()));
}

// tree-sitter.ts:651-653: a prefix operator over a generic call peels through its `argument`.
#[test]
fn a_prefix_operator_peels_to_its_argument() {
    let negated = peeled_callee("!settings.get<boolean>('X')");
    assert_eq!(negated, ("member_expression".into(), "settings.get".into()));
    assert_eq!(peeled_callee("void apiRequest<T>()"), ("identifier".into(), "apiRequest".into()));
}

// tree-sitter.ts:653: a comment written after `await` is skipped.
#[test]
fn a_comment_after_await_is_skipped() {
    assert_eq!(peeled_callee("await /* c */ g<T>(y)"), ("identifier".into(), "g".into()));
}

// tree-sitter.ts:650, 657: a callee with no prefix comes back as it is.
#[test]
fn a_callee_with_no_prefix_is_unchanged() {
    assert_eq!(peeled_callee("h<T>()"), ("identifier".into(), "h".into()));
}
