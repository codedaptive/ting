// codechi:test rit
//! Sibling unit tests of `rust_derived_trait_method`: a derive written on the type the receiver's written context selects
//! lends that type its derived trait's provided method; a plain struct beside it, or a namesake in another file, gets none.
//!
//! Derive evidence is a written-receiver fallback (`rustDerivedTraitMethod`, 26761–26794, tried at 26745), not part of
//! `rust_provided_method`. These cases call the derive helper with the receiver's type read in the call's context,
//! checking the selected declaration's own derives and rejecting plain or same-named declarations without them.

use super::rust_derived_trait_method::rust_derived_trait_method;
use ::resolve_base::context::MemoryContext;
use crate::rust::modules::rust_ref_offset;
use crate::rust::types::rust_read_type;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const DERIVED_SHAPE: &str = "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n#[derive(Shape)]\npub struct A;\npub struct B;\nfn f(b: B) {\n    let _last = 0;\n}\n";

/// The call `open` at `let _last` in `file` (source `src`), its receiver written as `ty` there.
fn open_on(ctx: &MemoryContext, src: &str, file: &str, ty: &str) -> Option<ResolvedRef> {
    let memo = RustMemo::default();
    let cx = RustCx { ctx, memo: &memo };
    let from = declared(ctx, file, "f");
    let r: UnresolvedRef = source_ref(
        src,
        "let _last",
        "open",
        &from.id,
        file,
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let written = RustWrittenType {
        text: ty.into(),
        file: file.into(),
        at: rust_ref_offset(&r, cx),
        ..Default::default()
    };
    rust_derived_trait_method(&rust_read_type(&written, &r, cx), "open", &r, cx)
}

/// Derive: `#[derive(Shape)]` belongs to `A`, the struct it is written on. The plain `B` written after it
/// gets no provided method from the derive, as the fork's `rustDerivedTraitMethod` reads only the selected declaration's
/// own attributes.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_derive_on_the_struct_before_does_not_lend_it_to_a_plain_struct() {
    let ctx = rust_project(&[("src/lib.rs", DERIVED_SHAPE)]);
    assert!(open_on(&ctx, DERIVED_SHAPE, "src/lib.rs", "B").is_none());
}

/// Control (derive): the struct the derive is written on gets the provided method.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_the_struct_with_the_derive_gets_the_provided_method_control() {
    let ctx = rust_project(&[("src/lib.rs", DERIVED_SHAPE)]);
    let open = declared(&ctx, "src/lib.rs", "open");
    let found =
        open_on(&ctx, DERIVED_SHAPE, "src/lib.rs", "A").expect("A's derived provided method");
    assert_eq!(found.target_node_id, open.id);
}

/// Derive, other file: a `#[derive(Shape)]` on another file's `Thing` does not lend the derive to the `Thing`
/// the call's own file declares, the one the fork's lookup selects.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn review_u2_a_derive_on_a_same_named_struct_in_another_file_is_not_lent() {
    let b_src =
        "use crate::shape::Shape;\npub struct Thing;\nfn f(t: Thing) {\n    let _last = 0;\n}\n";
    let ctx = rust_project(&[
        ("src/lib.rs", "pub mod shape;\npub mod a;\npub mod b;\n"),
        (
            "src/shape.rs",
            "pub trait Shape {\n    fn open(&self) -> u8 {\n        1\n    }\n}\n",
        ),
        (
            "src/a.rs",
            "use crate::shape::Shape;\n#[derive(Shape)]\npub struct Thing;\n",
        ),
        ("src/b.rs", b_src),
    ]);
    assert!(open_on(&ctx, b_src, "src/b.rs", "Thing").is_none());
}
