// codechi:test rit
use super::rust_scoped_key::rust_scoped_key;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
fn two_references_differ_by_position_and_kind() {
    let a = uref("f", "take", ReferenceKind::Edge(EdgeKind::Calls), "a.rs", Language::Rust, 2);
    let mut b = a.clone();
    assert_eq!(rust_scoped_key(&a), rust_scoped_key(&b));
    b.column = 11;
    assert_ne!(rust_scoped_key(&a), rust_scoped_key(&b));
    let c = uref("f", "take", ReferenceKind::FunctionRef, "a.rs", Language::Rust, 2);
    assert_ne!(rust_scoped_key(&a), rust_scoped_key(&c));
}
