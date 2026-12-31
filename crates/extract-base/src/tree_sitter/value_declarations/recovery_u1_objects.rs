// codechi:test zit
//! Recovery U1, object owners: assigned, late-exported, returned, RTK, Pinia and React-HOC object paths from the pinned
//! extractor, asserted through the entry point with each language's own grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn recovery_u1_js_assigned_dotted_object_method_is_owned_by_its_assignment_path() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    let result = extract_checked(
        "src/test.js",
        "function setup() { app.api.store = { load() { return fetch2(); } }; }",
        &native,
    );
    assert_eq!(kinds_named(&result, "load").len(), 1);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_global_root_object_assignment_owns_its_method_calls() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.methods = &["method_definition"];
    let result = extract_checked(
        "src/test.js",
        "window.store = { load() { return fetch2(); } };",
        &native,
    );
    assert_eq!(kinds_named(&result, "load").len(), 1);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_bare_identifier_assignment_below_module_level_mints_no_owner() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    let result = extract_checked(
        "src/test.js",
        "function setup() { store = { load() { return fetch2(); } }; }",
        &native,
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_js_object_key_strips_single_quote_delimiters() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/test.js",
        "const cfg = { 'single': () => one() };",
        &native,
    );
    assert_eq!(kinds_named(&result, "single").len(), 1);
}

#[test]
fn recovery_u1_js_object_pair_function_expression_value_is_a_named_function_owning_its_calls() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/test.js",
        "const o = { run: function () { return h(); } };",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
}

#[test]
fn recovery_u1_js_late_export_extracts_call_initializer_object_methods() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    native.methods = &["method_definition"];
    let result = extract_checked(
        "src/test.js",
        "const store = create(() => ({ save() { return persist(); } }));\nexport { store };",
        &native,
    );
    assert_eq!(kinds_named(&result, "save").len(), 1);
    assert_eq!(refs_from(&result, "save", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_js_curried_wrapper_argument_arrow_returned_object_methods_are_extracted() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    native.methods = &["method_definition"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => ({ run() { return go(); } }));",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_curried_wrapper_argument_block_return_object_methods_are_extracted() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    native.methods = &["method_definition"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(function () { return { run() { return go(); } }; });",
        &native,
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_rtk_config_only_endpoint_is_a_bare_function_spanning_its_builder_call() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/test.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &native,
    );
    assert_eq!(
        node_named(&result, "getPost").map(|n| (n.kind, n.signature.as_deref())),
        Some((NodeKind::Function, Some("build.query({ queryFn: makeQueryFn(url) })")))
    );
}

#[test]
fn recovery_u1_rtk_query_fn_literal_is_the_endpoint_function_owning_its_calls() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/test.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ queryFn: () => fetchPost() }) }) });",
        &native,
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_rtk_query_fn_wins_over_query_as_the_endpoint_handler() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/test.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ query: () => other(), queryFn: () => fetchPost() }) }) });",
        &native,
    );
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_pinia_setup_function_declaration_is_extracted_with_its_calls() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => { function add() { return persist(); } return { add }; });",
        &native,
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_pinia_setup_const_arrow_is_a_named_callable_with_its_calls() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => { const inc = () => persist2(); return { inc }; });",
        &native,
    );
    assert_eq!(kinds_named(&result, "inc"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "inc", EdgeKind::Calls), ["persist2"]);
}

#[test]
fn recovery_u1_react_memo_wrapped_pascal_component_is_a_component_node() {
    let mut native = Native::new("tsx", Language::Tsx);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/Card.tsx", "export const Card = memo(() => <div />);", &native);
    assert_eq!(node_named(&result, "Card").map(|n| n.kind), Some(NodeKind::Component));
}
