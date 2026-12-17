// codechi:test zit
//! Recovery U1, store collections and components: Vue store collections, the store-file heuristic, the whole-initializer
//! suppression, React HOC components and the Pinia options form, asserted through the entry point with each grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// The pinned TypeScript `isConst` reads the declaration's `const` keyword.
struct ConstKeyword;

impl MetadataHooks for ConstKeyword {
    fn is_const(&self, node: Node) -> bool {
        node.child(0).is_some_and(|c| c.kind() == "const")
    }
}

fn ts_store() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    native
}

fn ts_exporting_store() -> Native {
    let mut native = ts_store();
    native.metadata = Box::new(ExportAncestor);
    native
}

fn tsx_store() -> Native {
    let mut native = Native::new("tsx", Language::Tsx);
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ConstKeyword);
    native
}

#[test]
fn recovery_u1_vue_define_store_inline_actions_are_extracted_with_their_calls() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_vue_new_vuex_store_actions_are_extracted() {
    let result = extract_checked(
        "src/store.ts",
        "export const store = new Vuex.Store({ actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
}

#[test]
fn recovery_u1_vue_unrecognized_factory_collects_no_actions() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = makeStore('cart', { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_non_collection_key_is_not_collected() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { state: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_module_default_export_collects_actions_with_two_store_signals() {
    let result = extract_checked(
        "src/store.js",
        "export default { namespaced: true, actions: { add() { return persist(); } } };",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_vue_module_default_export_with_one_store_signal_collects_nothing() {
    let result = extract_checked(
        "src/store.js",
        "export default { actions: { add() { return persist(); } } };",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_non_exported_actions_const_is_collected_in_a_store_file() {
    let result = extract_checked(
        "src/store.js",
        "const actions = { [k]: () => persist() };\nexport default { namespaced: true };",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "[k]"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "[k]", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_vue_non_exported_actions_const_needs_a_second_store_signal() {
    let result = extract_checked(
        "src/store.js",
        "const actions = { [k]: () => persist() };",
        &ts_store(),
    );
    assert!(kinds_named(&result, "[k]").is_empty());
}

#[test]
fn recovery_u1_vue_separately_extracted_members_suppress_the_whole_initializer_walk() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { actions: { add() { return persist(); } }, boot: makeBoot() });",
        &ts_store(),
    );
    assert_eq!(refs_from(&result, "useCart", EdgeKind::Calls), Vec::<&str>::new());
}

#[test]
fn recovery_u1_react_forward_ref_wrapped_component_is_a_component_node() {
    let result = extract_checked("src/Card.tsx", "export const Card = forwardRef(() => <div />);", &tsx_store());
    assert_eq!(node_named(&result, "Card").map(|n| n.kind), Some(NodeKind::Component));
}

#[test]
fn recovery_u1_react_member_memo_wrapped_component_is_a_component_node() {
    let result = extract_checked("src/Card.tsx", "export const Card = React.memo(() => <div />);", &tsx_store());
    assert_eq!(node_named(&result, "Card").map(|n| n.kind), Some(NodeKind::Component));
}

#[test]
fn recovery_u1_react_lowercase_hoc_binding_is_not_a_component() {
    let result = extract_checked("src/card.tsx", "export const card = memo(() => <div />);", &tsx_store());
    assert_eq!(kinds_named(&result, "card"), [NodeKind::Constant]);
}

#[test]
fn recovery_u1_react_memo_of_an_imported_component_is_a_component_with_no_inner_render() {
    let result = extract_checked("src/Card.tsx", "export const Card = memo(Imported);", &tsx_store());
    assert_eq!(kinds_named(&result, "Card"), [NodeKind::Component]);
}

#[test]
fn recovery_u1_pinia_options_form_defines_no_setup_actions() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore({ add() { return persist(); } });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_non_object_collection_value_is_not_collected_and_the_initializer_is_walked() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { actions: makeActions() });",
        &ts_store(),
    );
    assert_eq!(refs_from(&result, "useCart", EdgeKind::Calls), ["defineStore", "makeActions"]);
}

#[test]
fn recovery_u1_vue_module_export_skips_non_collection_members() {
    let result = extract_checked(
        "src/store.js",
        "// Vuex\nexport default { namespaced: true, state: { add() { return persist(); } } };",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_store_factory_skips_a_non_object_argument_before_its_config() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore(makeId, { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_vue_store_factory_skips_a_spread_member_before_its_collection() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { ...base, actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
}

#[test]
fn recovery_u1_vue_member_factory_callee_collects_its_collections() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = pinia.defineStore('cart', { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add").len(), 1);
}

#[test]
fn recovery_u1_vue_member_factory_outside_the_set_collects_nothing() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = pinia.makeStore('cart', { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_module_export_that_is_not_an_object_collects_nothing() {
    let result = extract_checked(
        "src/store.js",
        "// namespaced\nexport default makeStore({ actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_vue_repeated_binding_name_is_one_store_signal() {
    let result = extract_checked(
        "src/store.js",
        "const actions = { [k]: () => persist() };\nconst again = actions;\nconst more = actions;",
        &ts_store(),
    );
    assert!(kinds_named(&result, "[k]").is_empty());
}

#[test]
fn recovery_u1_pinia_member_callee_define_store_is_not_a_setup_store() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = pinia.defineStore('cart', () => { const add = () => persist(); return { add }; });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_pinia_expression_body_setup_returns_its_object_members() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => ({ add: () => persist() }));",
        &ts_exporting_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

#[test]
fn recovery_u1_pinia_setup_non_function_argument_defines_no_actions() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', makeSetup);",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_pinia_setup_var_declaration_needs_a_configured_kind() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => { var add = () => persist(); return { add }; });",
        &ts_store(),
    );
    assert!(kinds_named(&result, "add").is_empty());
}

#[test]
fn recovery_u1_pinia_setup_extracts_each_declarator_arrow() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => { const count = 1, add = () => persist(); return { add }; });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:4075-4076, 3813-3824, 4113: a store call with no arguments collects nothing; the next declaration's collections are extracted.
#[test]
fn recovery_u1_vue_new_store_without_arguments_collects_nothing_and_its_sibling_still_does() {
    let result = extract_checked(
        "src/store.ts",
        "export const store = new Vuex.Store();\nexport const other = defineStore('cart', { actions: { add() { return persist(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:3826-3838, 4113-4114: every collection of one store call is extracted.
#[test]
fn recovery_u1_vue_every_collection_of_one_store_call_is_extracted_with_its_calls() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', { actions: { add() { return persist(); } }, getters: { total() { return sum(); } }, mutations: { bump() { return inc(); } } });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
    assert_eq!(kinds_named(&result, "total"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "total", EdgeKind::Calls), ["sum"]);
    assert_eq!(kinds_named(&result, "bump"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "bump", EdgeKind::Calls), ["inc"]);
}

// tree-sitter.ts:3851-3855: non-pair members of the default export are skipped.
#[test]
fn recovery_u1_vue_default_export_skips_a_spread_and_a_non_pair_member() {
    let result = extract_checked(
        "src/store.js",
        "// namespaced\nexport default { ...base, namespaced: true, actions: { add() { return persist(); } } };",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:3885-3899: non-declaration statements are skipped in the setup body.
#[test]
fn recovery_u1_pinia_setup_comment_child_is_skipped_and_the_declarator_arrow_extracted() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = defineStore('cart', () => { // note\n const count = 1, add = () => persist(); return { add }; });",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:4037-4040, 3571-3618: a call returning no object literal selects no object of functions.
#[test]
fn guard_recovery_u1_js_export_call_returning_a_non_object_extracts_no_members() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = create(() => makeState());",
        &ts_exporting_store(),
    );
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Function));
}

// tree-sitter.ts:4037-4042: an identifier value is neither an object nor a call.
#[test]
fn guard_recovery_u1_js_export_identifier_value_extracts_no_members() {
    let result = extract_checked("src/store.ts", "export const useCart = makeCart;", &ts_exporting_store());
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Function));
}

// tree-sitter.ts:4011-4015, 4037-4039: a direct object's function members are extracted.
#[test]
fn guard_recovery_u1_js_exported_direct_object_of_functions_extracts_its_methods() {
    let result = extract_checked(
        "src/store.ts",
        "export const actions = { add() { return persist(); } };",
        &ts_exporting_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:4040, 4048-4050, 4104: a returned object with an inline method is extracted member by member.
#[test]
fn recovery_u1_js_export_returned_object_with_an_inline_method_extracts_it() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = create(() => ({ add() { return persist(); } }));",
        &ts_exporting_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:3796-3806, 3505-3514: arrow and function pairs are inline functions.
#[test]
fn recovery_u1_js_export_returned_object_with_inline_arrow_and_function_pairs_extracts_both() {
    let result = extract_checked(
        "src/store.ts",
        "export const useCart = create(() => ({ add: () => persist(), sub: function () { return drop(); } }));",
        &ts_exporting_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
    assert_eq!(kinds_named(&result, "sub"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "sub", EdgeKind::Calls), ["drop"]);
}

// tree-sitter.ts:3796-3806, 4037-4050, 4095-4101: an all-shorthand returned object has no inline function, so its
// binding's initializer is walked under it (its `create` call stays owned); an inline-method object beside it is
// extracted member by member and its initializer is not walked.
#[test]
fn recovery_u1_js_export_returned_object_of_shorthand_members_is_walked_while_an_inline_one_is_extracted() {
    let result = extract_checked(
        "src/store.ts",
        "const add = () => persist();\nexport const useCart = create(() => ({ add }));\nexport const useBag = create(() => ({ put() { return store(); } }));",
        &ts_exporting_store(),
    );
    assert_eq!(refs_from(&result, "useCart", EdgeKind::Calls), ["create"]);
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(kinds_named(&result, "put"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "put", EdgeKind::Calls), ["store"]);
    assert!(refs_from(&result, "useBag", EdgeKind::Calls).is_empty());
}

// tree-sitter.ts:4050, 3540-3556: a later `export { name }` counts as exported.
#[test]
fn recovery_u1_js_late_named_export_extracts_the_returned_object_methods() {
    let result = extract_checked(
        "src/store.ts",
        "const useCart = create(() => ({ add() { return persist(); } }));\nexport { useCart };",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
}

// tree-sitter.ts:3851-3862: every actions/getters/mutations collection is extracted.
#[test]
fn recovery_u1_vue_module_export_extracts_every_collection_kind() {
    let result = extract_checked(
        "src/store.js",
        "// Vuex\nexport default { namespaced: true, actions: { add() { return persist(); } }, getters: { total() { return sum(); } }, mutations: { bump() { return inc(); } } };",
        &ts_store(),
    );
    assert_eq!(kinds_named(&result, "add"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "add", EdgeKind::Calls), ["persist"]);
    assert_eq!(kinds_named(&result, "total"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "total", EdgeKind::Calls), ["sum"]);
    assert_eq!(kinds_named(&result, "bump"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "bump", EdgeKind::Calls), ["inc"]);
}

// tree-sitter.ts:3858-3860: a non-object collection value is not extracted.
#[test]
fn guard_recovery_u1_vue_module_export_non_object_collection_collects_nothing() {
    let result = extract_checked(
        "src/store.js",
        "// namespaced\nexport default { namespaced: true, actions: makeActions() };",
        &ts_store(),
    );
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Function));
}

// tree-sitter.ts:3982-3988: the component carries the initializer signature.
#[test]
fn recovery_u1_react_hoc_component_carries_its_initializer_signature() {
    let result = extract_checked("src/Card.tsx", "export const Card = memo(() => <div />);", &tsx_store());
    assert_eq!(
        node_named(&result, "Card").map(|n| (n.kind, n.signature.as_deref())),
        Some((NodeKind::Component, Some("= memo(() => <div />)")))
    );
}

// tree-sitter.ts:3991: the loop continues after component extraction to the next declarator.
#[test]
fn recovery_u1_react_hoc_declarator_is_followed_by_an_ordinary_sibling() {
    let result = extract_checked(
        "src/Card.tsx",
        "export const Card = memo(() => <div />), plain = 1;",
        &tsx_store(),
    );
    assert_eq!(kinds_named(&result, "Card"), [NodeKind::Component]);
    assert_eq!(kinds_named(&result, "plain"), [NodeKind::Constant]);
}
