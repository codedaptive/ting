// codechi:test rit
//! Sibling unit tests of `match_rust_self_path`: a `Self::name` path selects the implementing type's own function of that name.
//! A name the implementing type does not declare is an authoritative absence, never a guess at another owner.

use super::match_rust_self_path::match_rust_self_path;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn make() -> Thing {\n        Thing\n    }\n    pub fn run() -> Thing {\n        Self::make()\n    }\n    pub fn lost() -> Thing {\n        Self::missing()\n    }\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_path_selects_the_implementing_types_own_function() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let make = declared(&ctx, "src/lib.rs", "make");
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "Self::make()",
        "Self::make",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let found = match match_rust_self_path("make", &r, cx) {
        RustCallResult::Answer(Some(found)) => found,
        other => panic!("expected the answer, got {other:?}"),
    };
    assert_eq!(found.target_node_id, make.id);
}

/// Enhanced control (absent name): `Thing` declares no `missing`, so the path is answered as absent, not guessed.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_path_to_a_name_the_type_does_not_declare_is_an_authoritative_absence() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let lost = declared(&ctx, "src/lib.rs", "lost");
    let r = source_ref(
        SRC,
        "Self::missing()",
        "Self::missing",
        &lost.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_self_path("missing", &r, cx),
        RustCallResult::Answer(None)
    ));
}
