// codechi:test rit
//! Sibling unit tests of `rust_self_wrapper`: a method whose explicit `self` type is `Pin`, `Box`, `Rc` or `Arc` (bare, by
//! reference, or path-qualified) names that wrapper. A lookalike such as `Pinned` is no wrapper, and so is a plain or
//! borrowed `self`, or a method with no signature to read.

use super::rust_self_wrapper::rust_self_wrapper;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method_with(signature: Option<&str>) -> Node {
    let mut m = node(
        "m",
        NodeKind::Method,
        "run",
        "T::run",
        "src/lib.rs",
        Language::Rust,
        1,
    );
    m.signature = signature.map(str::to_string);
    m
}

#[test]
fn a_pin_receiver_names_pin() {
    assert_eq!(
        rust_self_wrapper(&method_with(Some("(self: Pin<&mut Self>)"))).as_deref(),
        Some("Pin")
    );
}

#[test]
fn arc_rc_and_box_receivers_name_their_wrappers() {
    assert_eq!(
        rust_self_wrapper(&method_with(Some("(self: Arc<Self>)"))).as_deref(),
        Some("Arc")
    );
    assert_eq!(
        rust_self_wrapper(&method_with(Some("(self: &Rc<Self>)"))).as_deref(),
        Some("Rc")
    );
    assert_eq!(
        rust_self_wrapper(&method_with(Some("(mut self: Box<Self>)"))).as_deref(),
        Some("Box")
    );
}

#[test]
fn a_path_qualified_pin_receiver_names_pin() {
    assert_eq!(
        rust_self_wrapper(&method_with(Some("(self: std::pin::Pin<&mut Self>)"))).as_deref(),
        Some("Pin")
    );
}

/// Enhanced control (lookalike decoy): `Pinned` is not `Pin`, so it is no self-wrapper for lookup.
#[test]
fn a_wrapper_lookalike_is_not_a_wrapper() {
    assert!(rust_self_wrapper(&method_with(Some("(self: Pinned<Self>)"))).is_none());
}

#[test]
fn a_plain_borrowed_or_other_self_is_no_wrapper() {
    assert!(rust_self_wrapper(&method_with(Some("(&self)"))).is_none());
    assert!(rust_self_wrapper(&method_with(Some("(self)"))).is_none());
    assert!(rust_self_wrapper(&method_with(Some("(self: Foo<Self>)"))).is_none());
}

#[test]
fn a_method_with_no_signature_is_no_wrapper() {
    assert!(rust_self_wrapper(&method_with(None)).is_none());
}
