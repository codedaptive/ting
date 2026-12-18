// codechi:test rit
//! Sibling unit tests of `rust_first_arg_is`: a call's first argument, declared (or built) with the type, selects that type's
//! impl. A first argument declared as another type does not match, and a `fn` boundary stops the search for its declaration.

use super::rust_first_arg_is::rust_first_arg_is;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Sink;\npub struct Other;\nfn drain(s: &mut Sink) {\n    let _ = W::flush(s);\n}\nfn drain_other(o: &mut Other) {\n    let _ = W::flush(o);\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_first_argument_declared_as_the_type_matches_it() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "drain");
    let r = source_ref(
        SRC,
        "W::flush(s)",
        "W::flush",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_first_arg_is("Sink", &r, cx));
}

/// Enhanced control (wrong argument): `o` is declared `Other`, so the call's first argument is not a `Sink`.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_first_argument_declared_as_another_type_does_not_match() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "drain_other");
    let r = source_ref(
        SRC,
        "W::flush(o)",
        "W::flush",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(!rust_first_arg_is("Sink", &r, cx));
    assert!(rust_first_arg_is("Other", &r, cx));
}
