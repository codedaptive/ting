// codechi:test zit
//! Recovery U1, RTK shapes: endpoint creation that fails, handler search across the builder's arguments, tagged
//! templates in place of argument lists, and hook bindings that are not plain shorthand (extractRtkEndpoints,
//! rtkEndpointHandler, findRtkEndpointsObject, extractRtkHookBindings), asserted through the entry point with
//! JavaScript's own grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{all_refs, extract_checked, kinds_named, node_named, refs_from};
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

// tree-sitter.ts:3695-3703 with createNode (tree-sitter.ts:2059-2063): an empty key names no endpoint, so its
// builder call is never walked, while the next endpoint is created and walks its own call.
#[test]
fn recovery_u1_rtk_endpoint_with_an_empty_key_is_not_created_and_its_call_is_not_walked() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ \"\": build.query({ queryFn: makeEmpty(url) }), getPost: build.query({ queryFn: makeQueryFn(url) }) }) });",
        &js_owner(),
    );
    assert!(node_named(&result, "").is_none());
    assert!(!all_refs(&result, EdgeKind::Calls).contains(&"makeEmpty"));
    assert!(refs_from(&result, "getPost", EdgeKind::Calls).contains(&"makeQueryFn"));
}

// tree-sitter.ts:3715-3748: an object argument with no function member is passed over for the next object argument.
#[test]
fn recovery_u1_rtk_handler_search_moves_past_an_object_argument_without_functions() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ keepUnusedDataFor: 60 }, { queryFn: () => fetchPost() }) }) });",
        &js_owner(),
    );
    assert_eq!(kinds_named(&result, "getPost"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "getPost", EdgeKind::Calls), ["fetchPost"]);
}

// tree-sitter.ts:3714-3715, 3690-3697 (native shape): a tagged builder has a template_string for arguments, so
// it has no handler and becomes a config-only endpoint signed by its text.
#[test]
fn recovery_u1_rtk_tagged_template_builder_is_a_config_only_endpoint() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi({ endpoints: (build) => ({ getPost: build.query`posts` }) });",
        &js_owner(),
    );
    assert_eq!(
        node_named(&result, "getPost").map(|n| (n.kind, n.signature.as_deref())),
        Some((NodeKind::Function, Some("build.query`posts`")))
    );
}

// tree-sitter.ts:3643-3646 (native shape): a tagged `createApi` has a template_string for arguments, so no
// endpoints object is found, while a called sibling's endpoints are.
#[test]
fn recovery_u1_rtk_tagged_template_create_api_has_no_endpoints_object() {
    let result = extract_checked(
        "src/api.js",
        "export const api = createApi`${{ endpoints: (build) => ({ getPost: build.query({ queryFn: makeQueryFn(url) }) }) }}`;\nexport const api2 = createApi({ endpoints: (build) => ({ listPosts: build.query({ queryFn: makeListFn(url) }) }) });",
        &js_owner(),
    );
    assert!(kinds_named(&result, "getPost").is_empty());
    assert_eq!(kinds_named(&result, "listPosts"), [NodeKind::Function]);
}

// tree-sitter.ts:3764-3765: a binding with a default value is an object_assignment_pattern, not shorthand, so it is
// skipped while the plain shorthand binding beside it is minted.
#[test]
fn recovery_u1_rtk_hook_binding_with_a_default_value_is_not_extracted() {
    let mut native = js_owner();
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked(
        "src/api.js",
        "export const { useGetPostQuery = fallback, useListQuery } = api;",
        &native,
    );
    assert!(kinds_named(&result, "useGetPostQuery").is_empty());
    assert_eq!(
        node_named(&result, "useListQuery").map(|n| (n.kind, n.is_exported)),
        Some((NodeKind::Function, Some(true)))
    );
}
