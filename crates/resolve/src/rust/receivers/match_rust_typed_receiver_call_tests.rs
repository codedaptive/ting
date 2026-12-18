// codechi:test rit
//! Sibling unit tests of `match_rust_typed_receiver_call`: a call on a named binding answers from the binding's type. A binding
//! whose type is unread gives `Unread` (distinct from no answer), a name no binding holds is not applicable, and a method
//! its type does not declare is no project answer.

use super::match_rust_typed_receiver_call::match_rust_typed_receiver_call;
use crate::rust::types::RustCallResult;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const SRC: &str = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n}\nfn f(t: Thing) {\n    let u = mystery();\n    t.get();\n    u.get();\n    nothing.get();\n    t.missing();\n}\n";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_on_a_typed_binding_answers_from_its_type() {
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
        "t.get()",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let RustCallResult::Answer(Some(found)) = match_rust_typed_receiver_call("t", "get", &r, cx)
    else {
        panic!("expected Thing::get");
    };
    assert_eq!(found.target_node_id, get.id);
}

/// Enhanced control (unread): a binding whose type nothing reads is `Unread` at its line, not an answer and not absent.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_binding_whose_type_is_unread_gives_unread() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "u.get()",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_typed_receiver_call("u", "get", &r, cx),
        RustCallResult::Unread(_)
    ));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_receiver_no_binding_holds_is_not_applicable() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "nothing.get()",
        "get",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(matches!(
        match_rust_typed_receiver_call("nothing", "get", &r, cx),
        RustCallResult::NotApplicable
    ));
}

/// Enhanced control (undeclared method): `Thing` declares no `missing`, so the typed call is no project answer.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_the_binding_type_does_not_declare_is_no_project_answer() {
    let ctx = rust_project(&[("src/lib.rs", SRC)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let from = declared(&ctx, "src/lib.rs", "f");
    let r = source_ref(
        SRC,
        "t.missing()",
        "missing",
        &from.id,
        "src/lib.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(!matches!(
        match_rust_typed_receiver_call("t", "missing", &r, cx),
        RustCallResult::Answer(Some(_))
    ));
}
