// codechi:test zit
//! Recovery U1, assigned owners' scopes: which stack an assigned object's owner and members are created on, where
//! its data members and shorthand references run, when the owner is a value-read target, and how its written path
//! qualifies what it holds (extractOwnedObjectMembers, extractAssignedObjectOwner, objectOwnerPath), asserted through
//! the entry point with JavaScript's own grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use super::recovery_u1_obj_support::{container_of, fn_refs_from, qualified, value_reads};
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

// tree-sitter.ts:3391-3404, 3455-3471: a path on the global object creates its owner on the file-only stack, its
// members under the owner, its data members on the full enclosing stack, then restores the enclosing stack.
#[test]
fn recovery_u1_js_global_assignment_in_a_function_is_contained_by_the_file_and_restores_the_function_scope() {
    let result = extract_checked(
        "src/test.js",
        "function setup() { window.Store = { n: build(), load() { return fetch2(); } }; function inner() { return go(); } after(); }",
        &js_owner(),
    );
    assert_eq!(container_of(&result, "Store").map(|(kind, _)| kind), Some(NodeKind::File));
    assert_eq!(container_of(&result, "load"), Some((NodeKind::Variable, "Store".to_string())));
    assert_eq!(qualified(&result, "load"), Some("window.Store::load"));
    assert_eq!(container_of(&result, "inner"), Some((NodeKind::Function, "setup".to_string())));
    assert_eq!(refs_from(&result, "setup", EdgeKind::Calls), ["after", "build"]);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3392, 3453-3466: a dotted path off any other root keeps the enclosing stack, so the function that
// assigns it contains the owner, while the path as written qualifies the owner and its members.
#[test]
fn recovery_u1_js_dotted_assignment_in_a_function_keeps_the_function_as_container_and_the_path_as_qualifier() {
    let result = extract_checked(
        "src/test.js",
        "function setup() { app.Store = { load() { return fetch2(); } }; }",
        &js_owner(),
    );
    assert_eq!(container_of(&result, "Store"), Some((NodeKind::Function, "setup".to_string())));
    assert_eq!(qualified(&result, "Store"), Some("app.Store"));
    assert_eq!(container_of(&result, "load"), Some((NodeKind::Variable, "Store".to_string())));
    assert_eq!(qualified(&result, "load"), Some("app.Store::load"));
}

// tree-sitter.ts:3455 with HOST_GLOBAL_ROOTS (tree-sitter.ts:494): a multi-link path rooted at `globalThis` is global;
// one rooted at `self`, not in the set, is not.
#[test]
fn recovery_u1_js_multilink_global_this_path_is_global_but_another_root_is_not() {
    let result = extract_checked(
        "src/test.js",
        "function setup() { globalThis.App.Store = { load() { return one(); } }; self.Cache = { save() { return two(); } }; }",
        &js_owner(),
    );
    assert_eq!(container_of(&result, "Store").map(|(kind, _)| kind), Some(NodeKind::File));
    assert_eq!(qualified(&result, "Store"), Some("globalThis.App.Store"));
    assert_eq!(qualified(&result, "load"), Some("globalThis.App.Store::load"));
    assert_eq!(container_of(&result, "Cache"), Some((NodeKind::Function, "setup".to_string())));
}

// tree-sitter.ts:3391-3403, 3471: an assigned owner extracts with valuesUnderOwner false, so the literal's shorthand
// function reference and its data member's call belong to the enclosing function, once each, never to the owner.
#[test]
fn recovery_u1_js_assigned_object_data_calls_and_shorthand_refs_stay_with_the_enclosing_function() {
    let result = extract_checked(
        "src/test.js",
        "function handler() {}\nfunction setup() { app.Store = { handler, n: build(), load() { return fetch2(); } }; }",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "setup", EdgeKind::Calls), ["build"]);
    assert_eq!(fn_refs_from(&result, "setup"), ["handler"]);
    assert!(refs_from(&result, "Store", EdgeKind::Calls).is_empty());
    assert!(fn_refs_from(&result, "Store").is_empty());
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3393-3395 with the module-scope caller at tree-sitter.ts:4011-4013: a declared owner extracts with
// valuesUnderOwner true, so the same shorthand reference and data call belong to the owner.
#[test]
fn guard_recovery_u1_js_declared_object_data_calls_and_shorthand_refs_belong_to_the_owner() {
    let result = extract_checked(
        "src/test.js",
        "function handler() {}\nconst api = { handler, n: build(), load() { return fetch2(); } };",
        &js_owner(),
    );
    assert_eq!(refs_from(&result, "api", EdgeKind::Calls), ["build"]);
    assert_eq!(fn_refs_from(&result, "api"), ["handler"]);
    assert_eq!(refs_from(&result, "load", EdgeKind::Calls), ["fetch2"]);
}

// tree-sitter.ts:3448-3449: an object with no owned function member returns false before any node, and the walk
// goes on, so its calls stay with the enclosing function.
#[test]
fn guard_recovery_u1_js_data_only_object_assignment_mints_no_owner_and_its_calls_stay_with_the_function() {
    let result = extract_checked(
        "src/test.js",
        "function setup() { window.Store = { n: build() }; }",
        &js_owner(),
    );
    assert!(node_named(&result, "Store").is_none());
    assert_eq!(refs_from(&result, "setup", EdgeKind::Calls), ["build"]);
}

// tree-sitter.ts:3467 with captureValueRefScope (tree-sitter.ts:1296-1311): a bare module-level name and a path on
// the global object are value-read targets, read by a later function.
#[test]
fn recovery_u1_js_bare_and_global_assigned_owners_are_value_read_targets() {
    let result = extract_checked(
        "src/test.js",
        "window.Store = { load() { return one(); } };\nStock = { save() { return two(); } };\nfunction show() { return [Store, Stock]; }",
        &js_owner(),
    );
    assert_eq!(value_reads(&result, "show"), ["Stock", "Store"]);
}

// tree-sitter.ts:3465-3467: a dotted path off any other root is read through its object, so its last link is not a
// value-read target, while a global path in the same file is.
#[test]
fn recovery_u1_js_non_global_dotted_owner_is_not_a_value_read_target() {
    let result = extract_checked(
        "src/test.js",
        "App.Store = { load() { return one(); } };\nwindow.Other = { save() { return two(); } };\nfunction show() { return [Store, Other]; }",
        &js_owner(),
    );
    assert_eq!(value_reads(&result, "show"), ["Other"]);
}

// tree-sitter.ts:3470 with buildQualifiedName (tree-sitter.ts:2208-2222): the recorded path replaces the scope
// prefix for everything created under the owner, a function nested in a member included.
#[test]
fn recovery_u1_js_dotted_owner_path_qualifies_functions_nested_in_its_members() {
    let result = extract_checked(
        "src/test.js",
        "App.Store = { load() { function inner() { return go(); } return inner(); } };",
        &js_owner(),
    );
    assert_eq!(qualified(&result, "inner"), Some("App.Store::load::inner"));
    assert_eq!(refs_from(&result, "inner", EdgeKind::Calls), ["go"]);
}

// tree-sitter.ts:3486-3487: a member link that is not a property_identifier (a private name) ends the path, while a
// plain link written beside it in the same method still mints its owner.
#[test]
fn recovery_u1_js_private_name_member_link_mints_no_owner() {
    let mut native = js_owner();
    native.classes = &["class_declaration"];
    let result = extract_checked(
        "src/test.js",
        "class Box { #store; init(other) { other.#store = { load() { return one(); } }; other.cache = { save() { return two(); } }; } }",
        &native,
    );
    assert!(kinds_named(&result, "load").is_empty());
    assert!(node_named(&result, "#store").is_none());
    assert_eq!(kinds_named(&result, "save"), [NodeKind::Function]);
    assert_eq!(qualified(&result, "cache"), Some("other.cache"));
}
