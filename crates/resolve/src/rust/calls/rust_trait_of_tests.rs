// codechi:test rit
//! Sibling unit tests of `rust_trait_of`: a method names the trait that declares it when the trait is in the method's file
//! and its body holds the method's line. A method of a type that merely shares a trait's name, written outside that
//! trait's body, is not the trait's declaration.

use super::rust_trait_of::rust_trait_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// `trait Shape` at lines 1 to 11 of `src/lib.rs` (`node` ends an item ten lines after its start).
fn shape_trait(name: &str) -> Node {
    node(
        name,
        NodeKind::Trait,
        name,
        name,
        "src/lib.rs",
        Language::Rust,
        1,
    )
}

fn method(qualified: &str, line: u32) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node(
        qualified,
        NodeKind::Method,
        name,
        qualified,
        "src/lib.rs",
        Language::Rust,
        line,
    )
}

#[test]
fn a_method_inside_its_trait_body_names_that_trait() {
    let ctx = context_of(vec![shape_trait("Shape")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let found = rust_trait_of(&method("Shape::area", 5), cx).expect("the declaring trait");
    assert_eq!(found.name, "Shape");
    assert_eq!(found.kind, NodeKind::Trait);
}

#[test]
fn a_module_qualified_method_names_its_trait_by_the_segment_before_its_name() {
    let ctx = context_of(vec![shape_trait("Shape")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let found =
        rust_trait_of(&method("crate::shapes::Shape::area", 5), cx).expect("the declaring trait");
    assert_eq!(found.name, "Shape");
}

/// Enhanced control (trait namesake): an impl of `Shape` for a type named `Shape` written after the trait's body is
/// not the trait's own declaration, so it names no trait.
#[test]
fn a_method_written_outside_the_trait_body_is_not_its_declaration() {
    let ctx = context_of(vec![shape_trait("Shape")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_trait_of(&method("Shape::area", 20), cx).is_none());
}

/// Enhanced control (owner decoy): a method whose owner names no trait in its file is not a trait's method.
#[test]
fn a_method_whose_owner_names_no_trait_in_its_file_is_none() {
    let ctx = context_of(vec![shape_trait("Shape")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_trait_of(&method("Thing::area", 5), cx).is_none());
}

#[test]
fn a_method_with_no_owner_segment_is_none() {
    let ctx = context_of(vec![shape_trait("Shape")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_trait_of(&method("area", 5), cx).is_none());
}
