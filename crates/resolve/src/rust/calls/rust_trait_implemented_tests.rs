// codechi:test rit
//! Sibling unit tests of `rust_trait_implemented`: a trait is implemented for a name by a direct impl, or by a blanket impl
//! whose every bound the name meets. A blanket impl's bound the name does not hold leaves the trait unimplemented for it.

use super::rust_trait_implemented::rust_trait_implemented;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;

const LIB: &str = "pub trait Shape {\n    fn area(&self) -> u8 {\n        1\n    }\n}\npub struct Thing;\nimpl Shape for Thing {}\npub struct Other;\npub trait Wide {}\nimpl<T: Shape> Wide for T {}\n";

/// Whether `trait_name` is implemented for `name` in `LIB`, with the trait declared in `src/lib.rs`.
fn implemented(trait_name: &str, name: &str) -> bool {
    let ctx = rust_project(&[("src/lib.rs", LIB)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    rust_trait_implemented(trait_name, Some("src/lib.rs"), Some(name), &[], &[], cx, 0)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_direct_impl_for_the_name_implements_the_trait() {
    assert!(implemented("Shape", "Thing"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_with_no_impl_of_the_trait_does_not_implement_it() {
    assert!(!implemented("Shape", "Other"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_blanket_impl_applies_when_the_name_holds_its_bound() {
    assert!(implemented("Wide", "Thing"));
}

/// Enhanced control (bound not held): `Other` does not implement `Shape`, so `Wide`'s blanket impl does not reach it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_blanket_impl_does_not_apply_when_the_name_does_not_hold_its_bound() {
    assert!(!implemented("Wide", "Other"));
}
