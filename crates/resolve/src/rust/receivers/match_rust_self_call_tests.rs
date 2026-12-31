// codechi:test rit
//! Sibling unit tests of `match_rust_self_call`: `self.method()` answers the caller's own type's method of that name. A method
//! the type does not declare answers nothing.

use super::match_rust_self_call::match_rust_self_call;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n    pub fn run(&self) -> u8 {\n        self.get()\n    }\n    pub fn lost(&self) -> u8 {\n        self.missing()\n    }\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_call_answers_the_types_own_method() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let run = declared(&ctx, "src/lib.rs", "run");
    let r = source_ref(
        SRC,
        "self.get()",
        "self.get",
        &run.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert_eq!(
        match_rust_self_call("get", &r, cx).map(|found| found.target_node_id),
        Some(get.id)
    );
}

/// Enhanced control (undeclared): `Thing` declares no `missing`, so `self.missing()` answers nothing.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_self_call_to_a_method_the_type_does_not_declare_answers_nothing() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let lost = declared(&ctx, "src/lib.rs", "lost");
    let r = source_ref(
        SRC,
        "self.missing()",
        "self.missing",
        &lost.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(match_rust_self_call("missing", &r, cx).is_none());
}
