// codechi:test zit
//! Sibling tests for `peel_ts_js_receiver` (f2b04c92 tree-sitter.ts:631-679, peelTsJsReceiver 666) on native
//! TypeScript parses.

use super::peel_ts_js_receiver;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::tree_sitter::Node;

const SOURCE: &str = "(x).m(); x!.m(); (x as T).m(); (x satisfies T).m(); (<T>x).m(); (await x).m(); \
                      a && b!.c(); (x && y)!.z(); ((y as T)!).m(); f().m();";

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &SOURCE[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text))
}

/// The kind and text the receiver of `kind` written as `text` peels to.
fn peeled(kind: &str, text: &str) -> (String, String) {
    let mut answer = None;
    with_syntax("typescript", SOURCE, |root| {
        let node = find_text(root, kind, text).expect("the fixture writes the receiver");
        let inner = peel_ts_js_receiver(node);
        answer = Some((inner.kind().to_string(), SOURCE[inner.byte_range()].to_string()));
    });
    answer.expect("the fixture parsed")
}

fn x() -> (String, String) {
    ("identifier".into(), "x".into())
}

// tree-sitter.ts:631-640, 668-671: parentheses and a non-null assertion keep the same object.
#[test]
fn parentheses_and_non_null_peel_to_the_object() {
    assert_eq!(peeled("parenthesized_expression", "(x)"), x());
    assert_eq!(peeled("non_null_expression", "x!"), x());
}

// tree-sitter.ts:631-640, 668-671: `as` and `satisfies` keep the same object.
#[test]
fn as_and_satisfies_peel_to_the_expression() {
    assert_eq!(peeled("parenthesized_expression", "(x as T)"), x());
    assert_eq!(peeled("parenthesized_expression", "(x satisfies T)"), x());
}

// tree-sitter.ts:668-670: a `<T>x` type assertion's expression is its last named child, after the type.
#[test]
fn a_type_assertion_peels_to_its_last_named_child() {
    assert_eq!(peeled("parenthesized_expression", "(<T>x)"), x());
}

// tree-sitter.ts:631-640: `(await x)` calls on what `x` holds.
#[test]
fn an_await_peels_to_its_operand() {
    assert_eq!(peeled("parenthesized_expression", "(await x)"), x());
}

// tree-sitter.ts:660-665, 671-673: `a && b!.c()` parses as `(a && b)!.c()`, a non-null directly over the binary
// expression; the `!` belongs to the right operand.
#[test]
fn a_non_null_over_a_binary_expression_peels_to_its_right_operand() {
    assert_eq!(peeled("non_null_expression", "a && b!"), ("identifier".into(), "b".into()));
}

// tree-sitter.ts:671-673: only a binary expression directly under the `!` is split; written parentheses make the
// non-null's operand a parenthesized expression, which peels to the whole binary expression.
#[test]
fn a_non_null_over_written_parentheses_keeps_the_binary_expression() {
    let peeled = peeled("non_null_expression", "(x && y)!");
    assert_eq!(peeled, ("binary_expression".into(), "x && y".into()));
}

// tree-sitter.ts:667-676: the wrappers peel one after another.
#[test]
fn nested_wrappers_peel_to_the_innermost_object() {
    assert_eq!(peeled("parenthesized_expression", "((y as T)!)"), ("identifier".into(), "y".into()));
}

// tree-sitter.ts:667, 677: a receiver that is no wrapper comes back as it is.
#[test]
fn a_receiver_that_is_no_wrapper_is_unchanged() {
    assert_eq!(peeled("call_expression", "f()"), ("call_expression".into(), "f()".into()));
}
