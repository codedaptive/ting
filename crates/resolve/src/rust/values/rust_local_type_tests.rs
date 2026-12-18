// codechi:test rit
//! Sibling unit tests of `rust_local_type`: a bare name's type is the type of the binding visible at the site, and only
//! that binding. A later `let` shadows a parameter from its own statement on; a name nothing binds has no type.

use super::rust_local_type::rust_local_type;
use crate::rust::scope::rust_scopes_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Inner;\nfn f(x: Inner) {\n    let y = x;\n    let x: u8 = 1;\n    let after = x;\n}\n";

fn at(needle: &str) -> usize {
    SRC.find(needle).expect("the site is written")
}

fn reference() -> UnresolvedRef {
    source_ref(
        SRC,
        "let y",
        "x",
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::References),
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_parameter_types_the_name_the_body_uses() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let written =
        rust_local_type("x", at("let y"), &scopes, &reference(), cx, 0).expect("x's type");
    assert_eq!(written.text, "Inner");
}

/// Enhanced control (shadowing): after `let x: u8`, the name is the later binding, not the parameter.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_later_let_shadows_the_parameter_from_its_statement_on() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    let written =
        rust_local_type("x", at("let after"), &scopes, &reference(), cx, 0).expect("x's type");
    assert_eq!(written.text, "u8");
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_name_nothing_binds_has_no_type() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    assert!(rust_local_type("nothing", at("let y"), &scopes, &reference(), cx, 0).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_chain_deeper_than_three_has_no_local_type() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let scopes = rust_scopes_of("src/lib.rs", cx).expect("the file is read");
    assert!(rust_local_type("x", at("let y"), &scopes, &reference(), cx, 4).is_none());
}
