// codechi:test rit
//! Sibling unit tests of `rust_provided_method`: a trait's provided method answers for a type that implements the trait. A
//! type with no impl of the trait gets none, and two traits that both provide the method for the type are ambiguous.

use super::rust_provided_method::rust_provided_method;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const ONE_TRAIT: &str = "pub trait Shape {\n    fn describe(&self) -> u8 {\n        1\n    }\n}\npub struct Thing;\nimpl Shape for Thing {}\nfn f(t: Thing) {\n    let _last = 0;\n}\n";

const TWO_TRAITS: &str = "pub trait Shape {\n    fn describe(&self) -> u8 {\n        1\n    }\n}\npub trait Wide {\n    fn describe(&self) -> u8 {\n        2\n    }\n}\npub struct Thing;\nimpl Shape for Thing {}\nimpl Wide for Thing {}\nfn f(t: Thing) {\n    let _last = 0;\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_provided_method_of_a_trait_the_type_implements_answers_for_the_type() {
    let ctx = rust_project(&[("src/lib.rs", ONE_TRAIT)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let describe = declared(&ctx, "src/lib.rs", "describe");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        ONE_TRAIT,
        "let _last",
        "describe",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = rust_provided_method(Some("Thing"), &[], &[], "describe", &r, cx)
        .flatten()
        .expect("the provided method");
    assert_eq!(found.target_node_id, describe.id);
}

/// Enhanced control (no impl): a type that does not implement the trait gets no provided method from it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_with_no_impl_of_the_trait_gets_no_provided_method() {
    let ctx = rust_project(&[("src/lib.rs", ONE_TRAIT)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        ONE_TRAIT,
        "let _last",
        "describe",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_provided_method(Some("Other"), &[], &[], "describe", &r, cx).is_none());
}

/// Enhanced control (ambiguity): two traits the type implements both provide `describe`, so neither answer is taken.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn two_traits_providing_the_method_to_one_type_are_ambiguous() {
    let ctx = rust_project(&[("src/lib.rs", TWO_TRAITS)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        TWO_TRAITS,
        "let _last",
        "describe",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        rust_provided_method(Some("Thing"), &[], &[], "describe", &r, cx),
        Some(None)
    ));
}

/// A derive is no impl the index holds: `#[derive(Shape)] struct A` gets no provided method here (the fork's
/// `rustProvidedMethod`, 11700–11712). The written-receiver stage's `rust_derived_trait_method` reads derives.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_derive_alone_gives_no_provided_method() {
    let src = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n#[derive(Shape)]\npub struct A;\nfn f(a: A) {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        src,
        "let _last",
        "open",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_provided_method(Some("A"), &[], &[], "open", &r, cx).is_none());
}
