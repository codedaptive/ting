// codechi:test zit
//! Recovery U1, local objects: a named object literal written in a function body owns its function members as a
//! declared one does (extractLocalObjectOwner), asserted through the entry point with TypeScript's own grammar.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named, refs_from};
use super::recovery_u1_obj_support::{container_of, fn_refs_from, qualified};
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

fn ts_locals() -> Native {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    native.methods = &["method_definition"];
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ConstKeyword);
    native
}

#[test]
fn recovery_u1_local_const_object_owner_is_a_constant_with_its_object_signature() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { const cfg = { run() { return work(); } }; }",
        &ts_locals(),
    );
    assert_eq!(kinds_named(&result, "cfg"), [NodeKind::Constant]);
    assert_eq!(
        node_named(&result, "cfg").map(|n| (n.is_exported, n.signature.as_deref())),
        Some((Some(false), Some("= { run() { return work(); } }")))
    );
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["work"]);
}

#[test]
fn recovery_u1_local_let_object_owner_is_a_variable() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { let cfg = { run() { return work(); } }; }",
        &ts_locals(),
    );
    assert_eq!(kinds_named(&result, "cfg"), [NodeKind::Variable]);
}

#[test]
fn recovery_u1_local_object_owner_signature_caps_the_object_text_at_one_hundred_units() {
    let body = format!("{{ run() {{ return work(); }}, pad: \"{}\" }}", "x".repeat(90));
    let source = format!("function outer() {{ const cfg = {body}; }}");
    let result = extract_checked("src/test.ts", &source, &ts_locals());
    assert_eq!(
        node_named(&result, "cfg").and_then(|n| n.signature.clone()),
        Some(format!("= {}...", &body[..100]))
    );
}

#[test]
fn recovery_u1_local_object_owner_rejects_a_destructured_binding() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { const { cfg } = { run() { return work(); } }; }",
        &ts_locals(),
    );
    assert!(kinds_named(&result, "run").is_empty());
}

#[test]
fn recovery_u1_local_object_without_an_owned_function_member_mints_no_owner() {
    let result = extract_checked("src/test.ts", "function outer() { const cfg = { a: 1 }; }", &ts_locals());
    assert!(kinds_named(&result, "cfg").is_empty());
}

#[test]
fn recovery_u1_local_object_owner_annotation_references_its_type() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { const cfg: Foo = { run() { return work(); } }; }",
        &ts_locals(),
    );
    assert_eq!(refs_from(&result, "cfg", EdgeKind::References), ["Foo"]);
}

// tree-sitter.ts:3391-3403, 3428: a local owner extracts with valuesUnderOwner false, so its member is contained by
// the owner while the shorthand function reference and the data member's call stay with the function, once each.
#[test]
fn guard_recovery_u1_local_object_member_calls_use_the_owner_while_data_and_shorthand_refs_stay_with_the_function() {
    let result = extract_checked(
        "src/test.ts",
        "function handler() {}\nfunction outer() { const cfg = { handler, n: build(), run() { return work(); } }; }",
        &ts_locals(),
    );
    assert_eq!(container_of(&result, "cfg"), Some((NodeKind::Function, "outer".to_string())));
    assert_eq!(container_of(&result, "run"), Some((NodeKind::Constant, "cfg".to_string())));
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["work"]);
    assert_eq!(refs_from(&result, "outer", EdgeKind::Calls), ["build"]);
    assert_eq!(fn_refs_from(&result, "outer"), ["handler"]);
    assert!(refs_from(&result, "cfg", EdgeKind::Calls).is_empty());
    assert!(fn_refs_from(&result, "cfg").is_empty());
}

// tree-sitter.ts:3404: the enclosing stack is restored after the members, so a following nested function and call
// belong to the function again.
#[test]
fn guard_recovery_u1_local_object_owner_restores_the_function_scope_for_following_siblings() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { const cfg = { run() { return work(); } }; function inner() { return go(); } after(); }",
        &ts_locals(),
    );
    assert_eq!(container_of(&result, "inner"), Some((NodeKind::Function, "outer".to_string())));
    assert_eq!(qualified(&result, "inner"), Some("outer::inner"));
    assert_eq!(refs_from(&result, "outer", EdgeKind::Calls), ["after"]);
}

// tree-sitter.ts:3372, 3416: a declarator with no value has no owned object, while its sibling declarator in the same
// declaration still owns its member.
#[test]
fn guard_recovery_u1_local_declarator_without_a_value_mints_no_owner_beside_an_owned_sibling() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { let cfg, api = { run() { return work(); } }; }",
        &ts_locals(),
    );
    assert!(kinds_named(&result, "cfg").is_empty());
    assert_eq!(kinds_named(&result, "api"), [NodeKind::Variable]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["work"]);
}

// tree-sitter.ts:3372: an array is not an object kind, so an object inside it owns nothing and its call is walked
// under the function.
#[test]
fn guard_recovery_u1_local_array_of_objects_is_not_an_owner() {
    let result = extract_checked(
        "src/test.ts",
        "function outer() { const list = [{ run() { return work(); } }]; }",
        &ts_locals(),
    );
    assert!(kinds_named(&result, "list").is_empty());
    assert!(kinds_named(&result, "run").is_empty());
    assert_eq!(refs_from(&result, "outer", EdgeKind::Calls), ["work"]);
}
