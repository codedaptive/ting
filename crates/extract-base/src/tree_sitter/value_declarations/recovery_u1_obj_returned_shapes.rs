// codechi:test zit
//! Recovery U1, returned-object shapes: which curried-wrapper members of an exported store object become functions,
//! which initializer bodies yield no returned object (so the initializer is walked under the declared symbol), and
//! what a tagged-template initializer offers in place of an argument list (extractObjectLiteralFunctions,
//! findInitializerReturnedObject, functionReturnedObject, objectHasInlineFunctions, findPiniaSetupFn), asserted
//! through the entry point with each language's own grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{all_refs, extract_checked, kinds_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn js_exporting() -> Native {
    let mut native = Native::new("javascript", Language::Javascript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ExportAncestor);
    native
}

// tree-sitter.ts:3514-3518 with curriedWrapperBoundName (tree-sitter.ts:7418-7443): a wrapper whose callee is not
// itself a call binds no name, so its function is not extracted, and the store path does not walk it.
#[test]
fn recovery_u1_js_single_call_wrapper_pair_is_not_a_bound_function() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: wrap(function* () { return work(); }), run() { return go(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "other").is_empty());
    assert!(!all_refs(&result, EdgeKind::Calls).contains(&"work"));
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

// tree-sitter.ts:3516-3518: only the wrapper's first argument is read; an identifier there binds nothing and a
// function in second place is never considered.
#[test]
fn recovery_u1_js_curried_wrapper_reads_only_its_first_argument() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: Effect.fn(\"x\")(opts, function* () { return work(); }), run() { return go(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "other").is_empty());
    assert!(!all_refs(&result, EdgeKind::Calls).contains(&"work"));
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

// tree-sitter.ts:3516-3518: a curried wrapper applied to no argument has no first argument, so nothing is extracted.
#[test]
fn recovery_u1_js_curried_wrapper_applied_to_no_argument_extracts_nothing() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: Effect.fn(\"x\")(), run() { return go(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "other").is_empty());
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
}

// tree-sitter.ts:3586, 3622 with the walk at tree-sitter.ts:4096-4101: an arrow whose expression body is not an
// object returns none, so the initializer is walked under the declared symbol.
#[test]
fn guard_recovery_u1_js_non_object_expression_body_is_walked_under_the_declaration() {
    let result = extract_checked("src/test.js", "export const api = wrap(() => compute());", &js_exporting());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["compute", "wrap"]);
}

// tree-sitter.ts:3611-3622: only top-level return statements are scanned, so an object returned inside an `if` is
// not found, the method is not a member, and its call is walked under the declared symbol.
#[test]
fn guard_recovery_u1_js_block_without_a_top_level_object_return_finds_no_object() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => { if (ok) { return { run() { return go(); } }; } return null; });",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "run").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["go", "wrap"]);
}

// tree-sitter.ts:3597-3606: a parenthesized body unwraps only parentheses; a conditional inside them is another
// shape and yields no object.
#[test]
fn guard_recovery_u1_js_conditional_inside_a_parenthesized_body_yields_no_object() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => (ok ? { run() { return go(); } } : null));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "run").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["go", "wrap"]);
}

// tree-sitter.ts:3796-3806, 4048-4050: a generator pair is not an inline function, so an object holding only one is
// not extracted member by member and the initializer is walked under the declared symbol.
#[test]
fn guard_recovery_u1_js_returned_object_with_only_a_generator_pair_has_no_inline_function() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ gen: function* () { return work(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "gen").is_empty());
    assert_eq!(refs_from(&result, "svc", EdgeKind::Calls), ["create", "work"]);
}

// tree-sitter.ts:3573-3576 (native shape): a tagged template's `arguments` field is a template_string, present
// but holding no function argument, so no returned object is found and the substitution is walked under the symbol.
#[test]
fn guard_recovery_u1_js_tagged_template_initializer_offers_no_returned_object() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap`${() => ({ run() { return go(); } })}`;",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "run").is_empty());
    assert!(refs_from(&result, "api", EdgeKind::Calls).contains(&"go"));
}

// tree-sitter.ts:3865-3877 (native shape): a tagged `defineStore` has a template_string for arguments, so it has
// no setup function and its body's declarations are not extracted, while a called sibling store's are.
#[test]
fn recovery_u1_pinia_tagged_template_define_store_has_no_setup_function() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/store.ts",
        "export const useA = defineStore`${() => { function add() { return persist(); } return { add }; }}`;\nexport const useB = defineStore('b', () => { function save() { return persist2(); } return { save }; });",
        &native,
    );
    assert!(kinds_named(&result, "add").is_empty());
    assert_eq!(kinds_named(&result, "save").len(), 1);
    assert_eq!(refs_from(&result, "save", EdgeKind::Calls), ["persist2"]);
}
