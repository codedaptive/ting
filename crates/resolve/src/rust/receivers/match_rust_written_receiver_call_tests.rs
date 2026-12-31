// codechi:test rit
//! Sibling unit tests of `match_rust_written_receiver_call`: a call on a receiver written in the source (a struct literal, not
//! a bare lowercase name) is typed from that written receiver. An untyped lowercase root has no written receiver to read, so
//! the rule is not applicable.

use super::match_rust_written_receiver_call::match_rust_written_receiver_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing {\n    pub x: u8,\n}\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        self.x\n    }\n}\nfn f() {\n    let _ = Thing { x: 1 }.get();\n    let _ = y.get();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_struct_literal_receiver_is_typed_from_its_written_type() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let get = declared(&ctx, "src/lib.rs", "get");
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "Thing { x: 1 }.get()",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let RustCallResult::Answer(Some(found)) = match_rust_written_receiver_call(&r, cx) else {
        panic!("expected the literal type's get");
    };
    assert_eq!(found.target_node_id, get.id);
}

/// Enhanced control (untyped root): `y` is a lowercase name no written type gives, so there is no receiver to read.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_untyped_lowercase_receiver_is_not_applicable() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "y.get()",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_written_receiver_call(&r, cx),
        RustCallResult::NotApplicable
    ));
}
