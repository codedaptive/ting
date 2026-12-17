// codechi:test zit
//! Recovery U1, object paths: assigned owners and their rejections, the exported and returned-object shapes of store
//! initializers, and the RTK endpoint handler forms, asserted through the entry point with JavaScript's own grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn js_owner() -> Native {
    let mut native = Native::new("javascript", Language::Javascript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    native
}

/// The owner fixture with the export ancestor metadata, for tests whose declaration sits under `export`.
fn js_exporting() -> Native {
    let mut native = js_owner();
    native.metadata = Box::new(ExportAncestor);
    native
}

#[test]
fn recovery_u1_js_module_level_bare_identifier_assignment_owns_its_members() {
    let result = extract_checked(
        "src/test.js",
        "store = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "load").len(), 1);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_dotted_assignment_qualifies_the_owner_by_its_written_path() {
    let result = extract_checked(
        "src/test.js",
        "app.api.store = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert_eq!(node_named(&result, "store").map(|n| n.qualified_name.as_str()), Some("app.api.store"));
}

#[test]
fn recovery_u1_js_global_root_assignment_qualifies_the_owner_by_its_written_path() {
    let result = extract_checked(
        "src/test.js",
        "window.store = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert_eq!(node_named(&result, "store").map(|n| n.qualified_name.as_str()), Some("window.store"));
}

#[test]
fn recovery_u1_js_this_member_assignment_mints_no_owner() {
    let result = extract_checked(
        "src/test.js",
        "function setup() { this.store = { load() { return fetch2(); } }; }",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_js_module_exports_assignment_mints_no_owner() {
    let result = extract_checked(
        "src/test.js",
        "module.exports = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_js_prototype_assignment_mints_no_owner() {
    let result = extract_checked(
        "src/test.js",
        "Foo.prototype.bar = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_js_computed_subscript_assignment_mints_no_owner() {
    let result = extract_checked(
        "src/test.js",
        "app[key] = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_js_numeric_static_key_names_the_owned_function() {
    let result = extract_checked("src/test.js", "const o = { 1: () => work() };", &js_owner());
    assert_eq!(kinds_named(&result, "1"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_js_minified_path_keeps_object_members_unextracted() {
    let result = extract_checked(
        "src/app.min.js",
        "const api = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_tsx_object_literal_owns_its_function_members() {
    let mut native = Native::new("tsx", Language::Tsx);
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/api.tsx", "const api = { load() { return fetch2(); } };", &native);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_unexported_call_initializer_object_methods_are_not_extracted() {
    let result = extract_checked(
        "src/test.js",
        "const store = create(() => ({ save() { return persist(); } }));",
        &js_owner(),
    );
    assert!(kinds_named(&result, "save").is_empty());
}

#[test]
fn recovery_u1_js_export_default_name_marks_call_initializer_object_methods() {
    let result = extract_checked(
        "src/test.js",
        "const store = create(() => ({ save() { return persist(); } }));\nexport default store;",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "save").len(), 1);
}

#[test]
fn recovery_u1_js_export_list_boundary_rejects_a_longer_identifier() {
    let result = extract_checked(
        "src/test.js",
        "const items$ = create(() => ({ save() { return persist(); } }));\nexport { items$x };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "save").is_empty());
}

#[test]
fn recovery_u1_js_export_list_names_a_binding_with_a_dollar_sign() {
    let result = extract_checked(
        "src/test.js",
        "const items$ = create(() => ({ save() { return persist(); } }));\nexport { items$ };",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "save").len(), 1);
}

#[test]
fn recovery_u1_js_export_list_rejects_a_non_ascii_binding() {
    let result = extract_checked(
        "src/test.js",
        "const caf\u{e9} = create(() => ({ save() { return persist(); } }));\nexport { caf\u{e9} };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "save").is_empty());
}

#[test]
fn recovery_u1_js_direct_export_pair_arrow_member_is_extracted_with_its_calls() {
    let result = extract_checked(
        "src/test.js",
        "export const useStore = create(() => ({ save: () => persist() }));",
        &js_exporting(),
    );
    assert_eq!(kinds_named(&result, "save").len(), 1);
    assert_eq!(refs_from(&result, "save", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_js_returned_object_with_only_shorthand_members_extracts_no_member() {
    let result = extract_checked(
        "src/test.js",
        "export const useStore = create(() => ({ foo, bar }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "foo").is_empty());
}

#[test]
fn recovery_u1_js_curried_wrapper_pair_member_is_named_by_its_key() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: () => one(), getMode: Effect.fn(\"x\")(function* () { return work(); }) }));",
        &js_exporting(),
    );
    assert_eq!(kinds_named(&result, "getMode"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "getMode", EdgeKind::Calls), ["work"]);
}

#[test]
fn recovery_u1_js_returned_object_after_other_block_statements_is_found() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => { const x = 1; return { run() { return go(); } }; });",
        &js_exporting(),
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_returned_object_in_doubly_parenthesized_arrow_body_is_unwrapped() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => (({ run() { return go(); } })));",
        &js_exporting(),
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_initializer_call_nesting_is_searched_to_depth_four() {
    let source = format!(
        "export const api = {}() => ({{ run() {{ return go(); }} }}){};",
        "w(".repeat(5),
        ")".repeat(5)
    );
    let result = extract_checked("src/test.js", &source, &js_exporting());
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_initializer_call_nesting_beyond_depth_four_finds_no_object() {
    let source = format!(
        "export const api = {}() => ({{ run() {{ return go(); }} }}){};",
        "w(".repeat(6),
        ")".repeat(6)
    );
    let result = extract_checked("src/test.js", &source, &js_exporting());
    assert!(kinds_named(&result, "run").is_empty());
}

#[test]
fn recovery_u1_rtk_method_shorthand_endpoints_are_scanned() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints(build) { return ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }); } });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_inject_endpoints_builder_call_is_accepted() {
    let result = extract_checked(
        "src/api.js",
        "export const api = baseApi.injectEndpoints({ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_mutation_builder_is_accepted() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ savePost: build.mutation({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "savePost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_non_builder_callee_mints_no_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.other({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_rtk_first_function_is_the_handler_when_there_is_no_query_fn_or_query() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ transform: () => fetchPost() }) }) });",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_rtk_method_shorthand_query_fn_is_the_endpoint_function() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ queryFn(arg) { return fetchPost(); } }) }) });",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_rtk_hook_binding_without_a_query_or_mutation_suffix_is_not_extracted() {
    let result = extract_checked("src/api.js", "export const { useGetPost } = api;", &js_owner());
    assert!(kinds_named(&result, "useGetPost").is_empty());
}

// tree-sitter.ts:3575-3583: a non-function argument is skipped and the next arrow's returned object is found. The
// export metadata is needed: without it isExported is false (3928) and 4049-4050 never extract the object's methods.
#[test]
fn recovery_u1_js_initializer_search_skips_non_function_arguments() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(makeArgs, () => ({ run() { return go(); } }));",
        &js_exporting(),
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_rtk_non_rtk_callee_mints_no_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = configureApi({ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_rtk_non_exported_hook_binding_is_not_exported() {
    let result = extract_checked("src/api.js", "const { useGetPostQuery } = api;", &js_owner());
    assert_eq!(
        node_named(&result, "useGetPostQuery").map(|n| (n.kind, n.is_exported)),
        Some((NodeKind::Function, Some(false)))
    );
}

#[test]
fn recovery_u1_js_exports_root_assignment_mints_no_owner() {
    let result = extract_checked("src/test.js", "exports.load = { run() { return go(); } };", &js_owner());
    assert!(kinds_named(&result, "run").is_empty());
}

#[test]
fn recovery_u1_jsx_object_literal_owns_its_function_members() {
    let mut native = Native::new("jsx", Language::Jsx);
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/api.jsx", "const api = { load() { return fetch2(); } };", &native);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_assigned_object_keeps_its_leading_docstring() {
    let result = extract_checked(
        "src/test.js",
        "/** Store */\nstore = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(node_named(&result, "store")
        .and_then(|n| n.docstring.clone())
        .is_some_and(|d| d.contains("Store")));
}

#[test]
fn recovery_u1_js_assigned_object_signature_caps_the_object_text_at_one_hundred_units() {
    let body = format!("{{ load() {{ return fetch2(); }}, pad: \"{}\" }}", "x".repeat(90));
    let result = extract_checked("src/test.js", &format!("app.store = {body};"), &js_owner());
    assert_eq!(
        node_named(&result, "store").and_then(|n| n.signature.clone()),
        Some(format!("= {}...", &body[..100]))
    );
}

#[test]
fn recovery_u1_js_object_path_rooted_at_a_call_mints_no_owner() {
    let result = extract_checked(
        "src/test.js",
        "f().store = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn recovery_u1_rtk_non_object_config_argument_is_skipped_for_the_endpoints_argument() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi(makeConfig, { endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_non_endpoints_method_is_not_scanned() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ other(build) { return ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }); } });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_rtk_endpoint_value_must_be_a_builder_call() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: makeEndpoint(url), listPosts: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
    assert_eq!(kinds_named(&result, "listPosts"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_endpoint_callee_must_be_a_member_access() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_rtk_spread_member_does_not_stop_the_endpoint_scan() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ ...base, getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_infinite_query_builder_is_accepted() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPosts: build.infiniteQuery({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPosts"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_non_object_builder_argument_mints_a_config_only_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query(makeOpts) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_non_call_endpoint_value_mints_no_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: makeOpts, listPosts: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
    assert_eq!(kinds_named(&result, "listPosts"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_call_rooted_callee_mints_no_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = wrap()({ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_rtk_non_function_endpoints_value_is_passed_over_for_the_next_member() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: makeEndpoints, extra: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
}

#[test]
fn recovery_u1_js_curried_wrapper_call_without_an_argument_is_not_a_function() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: makeFn(), run() { return go(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "other").is_empty());
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_export_list_alias_names_the_late_export() {
    let result = extract_checked(
        "src/test.js",
        "const store = create(() => ({ save() { return persist(); } }));\nexport { store as api };",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "save").len(), 1);
}

#[test]
fn recovery_u1_js_exported_object_method_shorthand_is_extracted_with_its_calls() {
    let result = extract_checked(
        "src/test.js",
        "export const api = { load() { return fetch2(); } };",
        &js_exporting(),
    );
    assert_eq!(kinds_named(&result, "load").len(), 1);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn recovery_u1_js_exported_object_without_inline_functions_extracts_no_member() {
    let result = extract_checked("src/test.js", "export const useStore = { foo, bar };", &js_exporting());
    assert!(kinds_named(&result, "foo").is_empty());
    assert!(kinds_named(&result, "bar").is_empty());
}

#[test]
fn recovery_u1_js_shorthand_only_returned_object_has_a_live_sibling_control() {
    let result = extract_checked(
        "src/test.js",
        "export const useStore = create(() => ({ foo, bar }));\nexport const other = create(() => ({ save() { return persist(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "foo").is_empty());
    assert_eq!(kinds_named(&result, "save"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "save", EdgeKind::Calls), ["persist"]);
}

#[test]
fn guard_recovery_u1_js_generated_path_keeps_object_members_unextracted() {
    let result = extract_checked(
        "src/app.generated.js",
        "const api = { load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn guard_recovery_u1_js_webpack_runtime_bundle_keeps_object_members_unextracted() {
    let padding = "x".repeat(4200);
    let source = format!(
        "function __webpack_require__(m) {{ return m; }}\n// {padding}\nconst api = {{ load() {{ return fetch2(); }} }};"
    );
    let result = extract_checked("src/vendor/bundle.js", &source, &js_owner());
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn guard_recovery_u1_js_long_readable_script_keeps_object_members() {
    let padding = "// note\n".repeat(600);
    let source = format!("{padding}const api = {{ load() {{ return fetch2(); }} }};");
    let result = extract_checked("src/vendor/app.js", &source, &js_owner());
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn guard_recovery_u1_js_computed_method_key_is_not_an_owned_member() {
    let result = extract_checked(
        "src/test.js",
        "const api = { [k]() { return go(); }, load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "[k]").is_empty());
    assert!(kinds_named(&result, "k").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["go"]);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn guard_recovery_u1_js_generator_pair_value_is_an_owned_function() {
    let result = extract_checked(
        "src/test.js",
        "const api = { gen: function* () { return go(); } };",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "gen"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "gen", EdgeKind::Calls), ["go"]);
}

#[test]
fn guard_recovery_u1_js_spread_shorthand_and_data_members_are_not_owned() {
    let result = extract_checked(
        "src/test.js",
        "const api = { ...base, foo, n: 1, load() { return fetch2(); } };",
        &js_owner(),
    );
    assert!(kinds_named(&result, "foo").is_empty());
    assert!(kinds_named(&result, "n").is_empty());
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

#[test]
fn guard_recovery_u1_js_object_with_only_data_members_mints_no_owned_function() {
    let result = extract_checked("src/test.js", "const api = { a: 1, b: makeB() };", &js_owner());
    assert!(kinds_named(&result, "a").is_empty());
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["makeB"]);
}

#[test]
fn guard_recovery_u1_js_call_initializer_argument_object_is_not_an_owner() {
    let result = extract_checked(
        "src/test.js",
        "const api = makeApi({ load() { return fetch2(); } });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "load").is_empty());
}

#[test]
fn guard_recovery_u1_js_assignment_without_an_owned_object_value_mints_no_owner() {
    let result = extract_checked("src/test.js", "window.store = makeStore();", &js_owner());
    assert!(node_named(&result, "store").is_none());
}

#[test]
fn guard_recovery_u1_js_double_quoted_static_key_names_the_owned_function() {
    let result = extract_checked("src/test.js", "const o = { \"dq\": () => work() };", &js_owner());
    assert_eq!(kinds_named(&result, "dq"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_js_curried_wrapper_with_an_unbound_identifier_argument_extracts_no_function() {
    let result = extract_checked(
        "src/test.js",
        "export const svc = create(() => ({ other: Effect.fn(\"x\")(makeFn), run() { return go(); } }));",
        &js_exporting(),
    );
    assert!(kinds_named(&result, "makeFn").is_empty());
    assert!(kinds_named(&result, "other").is_empty());
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_first_eligible_returned_object_wins_over_later_arguments() {
    let result = extract_checked(
        "src/test.js",
        "export const api = wrap(() => ({ a() { return one(); } }), () => ({ b() { return go(); } }));",
        &js_exporting(),
    );
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Function]);
    assert!(kinds_named(&result, "b").is_empty());
}

#[test]
fn recovery_u1_rtk_query_key_is_the_handler_when_queryfn_is_absent() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ query: () => fetchPost() }) }) });",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_rtk_query_key_wins_over_an_earlier_function_member() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ transform: () => skip(), query: () => fetchPost() }) }) });",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

#[test]
fn recovery_u1_rtk_config_only_endpoint_owns_its_factory_calls_and_caps_its_signature() {
    // No function-valued member, so rtkEndpointHandler (tree-sitter.ts:3713-3750) finds no handler; an arrow here
    // would be the first-function fallback and the endpoint would not be config-only.
    let call = "build.query({ queryFn: makeQueryFn(url), transformResponse: pick(dataKey), keepUnusedDataFor: 60 })";
    let source = format!("export const api = createApi({{ endpoints: (build) => ({{ getPost: {call} }}) }});");
    let result = extract_checked("src/api.js", &source, &js_owner());
    assert!(refs_from(&result, "getPost", EdgeKind::Calls).contains(&"makeQueryFn"));
    assert_eq!(
        node_named(&result, "getPost").and_then(|n| n.signature.clone()),
        Some(call[..80].to_string())
    );
}

#[test]
fn recovery_u1_rtk_config_only_siblings_each_own_their_factory_calls() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }), listPosts: build.query({ queryFn: makeListFn(url) }) }) });",
        &js_owner(),
    );
    assert!(refs_from(&result, "getPost", EdgeKind::Calls).contains(&"makeQueryFn"));
    assert!(refs_from(&result, "listPosts", EdgeKind::Calls).contains(&"makeListFn"));
    assert!(!refs_from(&result, "listPosts", EdgeKind::Calls).contains(&"makeQueryFn"));
}

#[test]
fn recovery_u1_rtk_aliased_hook_binding_is_not_extracted() {
    let result = extract_checked(
        "src/api.js",
        "export const { useGetPostQuery: alias, useListQuery } = api;",
        &js_owner(),
    );
    assert!(kinds_named(&result, "useGetPostQuery").is_empty());
    assert!(kinds_named(&result, "alias").is_empty());
    assert_eq!(kinds_named(&result, "useListQuery"), [NodeKind::Function]);
}

#[test]
fn recovery_u1_rtk_exported_hook_binding_beside_a_rest_element_is_a_generated_function() {
    let result = extract_checked(
        "src/api.js",
        "export const { useGetPostQuery, ...rest } = api;",
        &js_exporting(),
    );
    assert_eq!(
        node_named(&result, "useGetPostQuery").map(|n| (n.kind, n.is_exported, n.signature.clone())),
        Some((NodeKind::Function, Some(true), Some("= RTK Query generated hook".to_string())))
    );
}
