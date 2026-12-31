// codechi:test zit
//! `declarator_bound_function` on native JavaScript and Python parses (f2b04c92 tree-sitter.ts:7313-7334, #1669).

use super::declarator_bound_function::declarator_bound_function;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use crate::tree_sitter::WalkSource;

fn bound(grammar: &str, language: Language, function_kind: &str, source: &str) -> bool {
    let mut bound = false;
    with_syntax(grammar, source, |root| {
        bound = declarator_bound_function(find(root, function_kind).expect("function"), &WalkSource::utf8(source), language);
    });
    bound
}

fn js(function_kind: &str, source: &str) -> bool {
    bound("javascript", Language::Javascript, function_kind, source)
}

// Pinned (tree-sitter.ts:7328-7333): an arrow or function expression that is a plain declarator's whole value.
#[test]
fn whole_value_of_a_plain_declarator_is_bound() {
    assert!(js("arrow_function", "const handleClear = () => {};"));
    assert!(js("function_expression", "const handleClear = function () {};"));
}

// Pinned (tree-sitter.ts:7333): a destructuring declarator binds no name.
#[test]
fn destructuring_declarator_is_not_bound() {
    assert!(!js("arrow_function", "const { a } = () => {};"));
}

// Pinned (tree-sitter.ts:7329-7330): a conditional or parenthesized value is not the declarator's direct value.
#[test]
fn conditional_or_parenthesized_value_is_not_bound() {
    assert!(!js("arrow_function", "const h = ok ? () => {} : null;"));
    assert!(!js("arrow_function", "const h = (() => {});"));
}

// Pinned (tree-sitter.ts:7320-7327): outside the JS family nothing is declarator-bound.
#[test]
fn python_lambda_is_not_bound() {
    assert!(!bound("python", Language::Python, "lambda", "h = lambda: 1\n"));
}
