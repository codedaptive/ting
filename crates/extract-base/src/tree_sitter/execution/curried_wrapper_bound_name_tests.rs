// codechi:test zit
//! `curried_wrapper_bound_name` on native JavaScript and Python parses (f2b04c92 tree-sitter.ts:7396-7459, #1747).

use super::curried_wrapper_bound_name::curried_wrapper_bound_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::Language;
use crate::tree_sitter::WalkSource;

/// The text of the binding that names the first `function_kind` node of `source`.
fn bound_name(grammar: &str, language: Language, function_kind: &str, source: &str) -> Option<String> {
    let mut name = None;
    with_syntax(grammar, source, |root| {
        let function = find(root, function_kind).expect("function");
        name = curried_wrapper_bound_name(function, &WalkSource::utf8(source), language).map(|n| source[n.byte_range()].to_string());
    });
    name
}

fn js(function_kind: &str, source: &str) -> Option<String> {
    bound_name("javascript", Language::Javascript, function_kind, source)
}

// Pinned (tree-sitter.ts:7442-7443, 7456-7458): the first argument of a call whose callee is a call is named by the
// declarator; generators included.
#[test]
fn second_application_of_a_curried_wrapper_names_the_function() {
    let source = "const run = Effect.fn(\"Session.run\")(function* () {});";
    assert_eq!(js("generator_function", source).as_deref(), Some("run"));
    assert_eq!(js("arrow_function", "const view = connect(mapState)(() => {});").as_deref(), Some("view"));
}

// Pinned (tree-sitter.ts:7450-7455): in an object the pair's key names it, when the call is the pair's value.
#[test]
fn curried_wrapper_in_a_pair_is_named_by_the_key() {
    let source = "const svc = { getMode: Effect.fn(\"m\")(function* () {}) };";
    assert_eq!(js("generator_function", source).as_deref(), Some("getMode"));
}

// Pinned (tree-sitter.ts:7442-7443): a one-call form such as `useMemo(() => …, [])` stays anonymous.
#[test]
fn single_call_argument_stays_anonymous() {
    assert_eq!(js("arrow_function", "const m = useMemo(() => 1, []);"), None);
}

// Pinned (tree-sitter.ts:7434-7437): only the first argument is the wrapped function.
#[test]
fn later_argument_stays_anonymous() {
    assert_eq!(js("arrow_function", "const r = wrap(\"x\")(a, () => {});"), None);
}

// Pinned (tree-sitter.ts:7456-7458): a destructuring binder names nothing.
#[test]
fn destructuring_binder_names_nothing() {
    assert_eq!(js("arrow_function", "const { a } = wrap(\"x\")(() => {});"), None);
}

// Pinned (tree-sitter.ts:7419-7433): outside the JS family nothing is named, whatever the shape.
#[test]
fn python_lambda_is_never_named() {
    assert_eq!(bound_name("python", Language::Python, "lambda", "run = wrap(\"x\")(lambda: 1)\n"), None);
}
