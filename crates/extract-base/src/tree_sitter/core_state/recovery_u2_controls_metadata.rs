// codechi:test zit
//! Recovery U2, controls: each MetadataHooks flag reaches the node field it names, and an unset hook leaves the field
//! absent. is_const has no Node field, so it is observed as the Constant kind the walker gives a const declaration.
//! modifiers has no field on the shared Node and is not drafted here; see the coverage reconciliation.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use crate::tree_sitter::MetadataHooks;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::Visibility;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct AllFlags;

impl MetadataHooks for AllFlags {
    fn signature(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("sig".to_string())
    }
    fn visibility(&self, _node: Node) -> Option<Visibility> {
        Some(Visibility::Public)
    }
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(true)
    }
    fn is_async(&self, _node: Node) -> Option<bool> {
        Some(true)
    }
    fn is_static(&self, _node: Node) -> Option<bool> {
        Some(true)
    }
    fn is_abstract(&self, _node: Node) -> bool {
        true
    }
    fn is_const(&self, _node: Node) -> bool {
        true
    }
    fn return_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("R".to_string())
    }
    fn decorators(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        Some(vec!["d".to_string()])
    }
    fn type_parameters(&self, _node: Node, _source: &WalkSource<'_>) -> Option<Vec<String>> {
        Some(vec!["T".to_string()])
    }
}

fn flagged(configure: impl FnOnce(&mut Native)) -> Native {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.metadata = Box::new(AllFlags);
    configure(&mut native);
    native
}

// Expected: the signature hook's text is stored as the node's signature.
#[test]
fn recovery_u2_metadata_signature_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.signature.as_deref()), Some("sig"));
}

// Expected: the visibility hook's value is stored as the node's visibility.
#[test]
fn recovery_u2_metadata_visibility_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").map(|n| n.visibility == Some(Visibility::Public)), Some(true));
}

// Expected: the is_exported hook's flag is stored as the node's exported flag.
#[test]
fn recovery_u2_metadata_is_exported_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.is_exported), Some(true));
}

// Expected: the is_async hook's flag is stored as the node's async flag.
#[test]
fn recovery_u2_metadata_is_async_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.is_async), Some(true));
}

// Expected: the is_static hook's flag is stored as the node's static flag.
#[test]
fn recovery_u2_metadata_is_static_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.is_static), Some(true));
}

// Guard, covered (tree-sitter.ts:2808-2810, 2363-2381): a true is_abstract is stored on a method node, a member of a
// class-like owner (a trait mapped as an interface); an ordinary function keeps no abstract flag. An `impl` block is
// no class-like owner, so its member would be a function.
#[test]
fn recovery_u2_metadata_is_abstract_is_stored_on_a_method_only() {
    let method = flagged(|n| {
        n.interfaces = &["trait_item"];
        n.methods = &["function_item"];
    });
    let result = extract_checked("src/test.rs", "trait T { fn m(&self) {} }", &method);
    assert_eq!(node_named(&result, "m").and_then(|n| n.is_abstract), Some(true));
    let function = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&function, "f").and_then(|n| n.is_abstract), None);
}

// Expected: a true is_const makes the const declaration a Constant rather than a Variable.
#[test]
fn recovery_u2_metadata_is_const_makes_a_const_declaration_a_constant() {
    let native = flagged(|n| n.variables = &["const_item"]);
    let result = extract_checked("src/test.rs", "const X: u8 = 1;", &native);
    assert_eq!(kinds_named(&result, "X"), [NodeKind::Constant]);
}

// Expected: the return_type hook's text is stored as the node's return type.
#[test]
fn recovery_u2_metadata_return_type_is_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.return_type.as_deref()), Some("R"));
}

// Expected: the decorators hook's list is stored as the node's decorators.
#[test]
fn recovery_u2_metadata_decorators_are_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.decorators.clone()), Some(vec!["d".to_string()]));
}

// Expected: the type_parameters hook's list is stored as the node's type parameters.
#[test]
fn recovery_u2_metadata_type_parameters_are_stored_on_the_node() {
    let result = extract_checked("src/test.rs", "fn f() {}", &flagged(|_| {}));
    assert_eq!(node_named(&result, "f").and_then(|n| n.type_parameters.clone()), Some(vec!["T".to_string()]));
}

// Expected: with the unit metadata hooks, every flag stays absent on the node.
#[test]
fn recovery_u2_metadata_hooks_left_unset_leave_every_flag_absent() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    let node = node_named(&result, "f").expect("f");
    assert_eq!((node.signature.as_deref(), node.is_exported, node.decorators.as_ref()), (None, None, None));
}
