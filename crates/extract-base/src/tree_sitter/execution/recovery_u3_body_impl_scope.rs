// codechi:test rit
//! Test-only native controls for Rust `impl Trait for Type` attribution (recovery U3). Each expectation is the pinned
//! result from f2b04c92 src/extraction/tree-sitter.ts extractRustImplItem (8208-8245) and findTypeInScope
//! (8264-8276), with rustImplTypeName (languages/rust.ts 53-71): the implementing type is a struct, union, enum or
//! class node found in the nearest visible scope, earliest first; a path searches the file scope only.

use super::native_fixture::Native;
use super::observe::{extract_checked, refs_from};
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn rust_trait_options() -> WalkerOptions {
    WalkerOptions {
        interface_kind: Some(NodeKind::Trait),
        ..WalkerOptions::default()
    }
}

fn rust_native() -> Native {
    Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        unions: &["union_item"],
        enums: &["enum_item"],
        interfaces: &["trait_item"],
        walker_options: rust_trait_options,
        ..Native::bound("rust", Language::Rust)
    }
}

/// Ids of every node named `name`, in extraction order.
fn ids_named<'a>(result: &'a ExtractionResult, name: &str) -> Vec<&'a str> {
    result
        .nodes
        .iter()
        .filter(|n| n.name == name)
        .map(|n| n.id.as_str())
        .collect()
}

/// The node ids every `implements` reference is emitted from, in emission order.
fn implementors(result: &ExtractionResult) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
        .map(|r| r.from_node_id.as_str())
        .collect()
}

// Pinned (extractRustImplItem 8219-8223 with rustImplTypeName rust.ts 60-69): a generic implementing type `Buf<T>`
// and a reference `&'a Target` both name their underlying type, which implements the trait.
#[test]
fn recovery_u3_rust_generic_and_reference_implementing_types_are_unwrapped() {
    let result = extract_checked(
        "src/test.rs",
        "struct Buf<T>(T);\nstruct Target { x: u32 }\nimpl<T> Source for Buf<T> {}\nimpl<'a> Greet for &'a Target {}\n",
        &rust_native(),
    );
    assert_eq!(ids_named(&result, "Buf").len(), 1);
    assert_eq!(ids_named(&result, "Target").len(), 1);
    assert_eq!(refs_from(&result, "Buf", EdgeKind::Implements), ["Source"]);
    assert_eq!(refs_from(&result, "Target", EdgeKind::Implements), ["Greet"]);
}

// Pinned (4fdda779 findTypeInScope, tree-sitter.ts:8384-8569): `crate::Target<u8>` is a path once the generic wrapper
// is unwrapped, and `crate` anchors it at the file root, so the impl in `f` links the file's `Target`, not the one
// declared in `f`.
#[test]
fn recovery_u3_rust_path_under_a_generic_wrapper_searches_the_file_scope() {
    let result = extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\nfn f() {\n    struct Target { y: u32 }\n    impl Show for crate::Target<u8> {}\n}\n",
        &rust_native(),
    );
    let targets = ids_named(&result, "Target");
    assert_eq!(targets.len(), 2);
    assert_eq!(implementors(&result), [targets[0]]);
}

// Pinned (IMPL_TARGET_KINDS 8248: struct, union, enum, class): an enum and a union implement the traits their impls
// name.
#[test]
fn recovery_u3_rust_enum_and_union_are_impl_targets() {
    let result = extract_checked(
        "src/test.rs",
        "enum E { A }\nunion U { a: u32 }\nimpl Greet for E {}\nimpl Greet for U {}\n",
        &rust_native(),
    );
    assert_eq!(ids_named(&result, "E").len(), 1);
    assert_eq!(ids_named(&result, "U").len(), 1);
    assert_eq!(refs_from(&result, "E", EdgeKind::Implements), ["Greet"]);
    assert_eq!(refs_from(&result, "U", EdgeKind::Implements), ["Greet"]);
}

// Pinned (findTypeInScope 8265-8268): a trait node is not an impl target kind, so an impl naming it finds no
// candidate and links nothing.
#[test]
fn guard_recovery_u3_rust_trait_named_as_the_type_is_not_an_impl_target() {
    let result = extract_checked(
        "src/test.rs",
        "trait Shape {}\nimpl Greet for Shape {}\n",
        &rust_native(),
    );
    assert_eq!(ids_named(&result, "Shape").len(), 1);
    assert_eq!(implementors(&result), Vec::<&str>::new());
}

// Pinned (findTypeInScope 8269-8274): the search walks the scope stack outward, so an impl inside a fn body finds a
// type declared at file scope when the fn declares none.
#[test]
fn recovery_u3_rust_impl_in_a_fn_finds_the_file_scope_type() {
    let result = extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\nfn f() {\n    impl Greet for Target {}\n}\n",
        &rust_native(),
    );
    assert_eq!(ids_named(&result, "Target").len(), 1);
    assert_eq!(refs_from(&result, "Target", EdgeKind::Implements), ["Greet"]);
}

// Pinned (findTypeInScope 8269-8275): a type declared in a nested fn is not on the impl's scope stack, so the impl
// in the outer fn finds nothing.
#[test]
fn guard_recovery_u3_rust_type_in_a_nested_fn_is_not_visible_to_the_outer_impl() {
    let result = extract_checked(
        "src/test.rs",
        "fn outer() {\n    fn inner() {\n        struct L { x: u32 }\n    }\n    impl Greet for L {}\n}\n",
        &rust_native(),
    );
    assert_eq!(ids_named(&result, "L").len(), 1);
    assert_eq!(implementors(&result), Vec::<&str>::new());
}

// Pinned (findTypeInScope 8272 `candidates.find`): within one scope the earliest-declared type wins. An inline `mod`
// mints no node, so its `Target` is a second file-scope candidate declared after the first.
#[test]
fn recovery_u3_rust_earliest_type_in_the_scope_is_the_implementor() {
    let result = extract_checked(
        "src/test.rs",
        "struct Target { x: u32 }\nmod m {\n    struct Target { y: u32 }\n}\nimpl Greet for Target {}\n",
        &rust_native(),
    );
    let targets = ids_named(&result, "Target");
    assert_eq!(targets.len(), 2);
    assert_eq!(implementors(&result), [targets[0]]);
}
