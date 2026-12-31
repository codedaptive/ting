// codechi:test rit
//! Sibling unit tests of `rust_chained_call_by_name`: a call at the end of a written chain is looked up by its bare name, and
//! the chain's links are kept for the receiver rules. Only a call reference qualifies, and a single field link on `self` is
//! left to the self-field rule.

use super::rust_chained_call_by_name::rust_chained_call_by_name;
use crate::rust::scope::rust_scoped_key;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nfn f(x: Thing) {\n    x.inner().run();\n    x.run();\n}\n";

fn call(name: &str) -> ::resolve_base::types::UnresolvedRef {
    source_ref(
        SRC,
        "x.inner().run()",
        name,
        "from",
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    )
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_chain_call_is_looked_up_by_its_bare_name_with_its_links_kept() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = call("x.inner().run");
    let by_name = rust_chained_call_by_name(&r, cx).expect("the chain's tail call");
    assert_eq!(by_name.reference_name, "run");
    let chain = cx
        .memo
        .chains
        .get(&rust_scoped_key(&by_name))
        .expect("the chain's links");
    assert_eq!(chain, vec!["x".to_string(), "inner()".to_string()]);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_reference_that_is_no_call_is_not_a_chain() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = call("x.inner().run");
    r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    assert!(rust_chained_call_by_name(&r, cx).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_non_rust_reference_is_not_a_chain() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let mut r = call("x.inner().run");
    r.language = Language::Swift;
    assert!(rust_chained_call_by_name(&r, cx).is_none());
}

/// Enhanced control (single self field): `self.inner.get` has one field link on `self`, which the self-field rule types, so
/// it is not a chain here.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_single_field_link_on_self_is_left_to_the_self_field_rule() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = call("self.inner.get");
    assert!(rust_chained_call_by_name(&r, cx).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_plain_call_with_no_chain_is_not_a_chain() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = call("run");
    assert!(rust_chained_call_by_name(&r, cx).is_none());
}
