// codechi:test rit
//! Unread binding lines constrain shared Rust inference without becoming authoritative type evidence.

use super::rust_shared_receiver_call::rust_shared_receiver_call;
use crate::swift::type_visibility::SwiftMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_hidden_external_type_rejects_but_a_hidden_project_type_leaves_the_guess_open() {
    for (ty, rejection) in [("Vec", true), ("Pool", false)] {
        let source = format!("struct Pool;\nfn caller() {{\n    let heap= {ty}::new();\n    let heap = spare();\n    heap.frobnicate();\n}}\n");
        let ctx = rust_project(&[("src/lib.rs", &source)]);
        let r = uref(
            "caller",
            "heap.frobnicate",
            EdgeKind::Calls.into(),
            "src/lib.rs",
            Language::Rust,
            5,
        );
        let answer = rust_shared_receiver_call(
            "heap",
            "frobnicate",
            &r,
            &ctx,
            &SwiftMemo::default(),
            Some(4),
        );
        assert_eq!(answer, rejection.then_some(None), "{ty}");
    }
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_an_unread_nonproject_pin_does_not_guess_a_pointees_method() {
    let source = "struct Pool;\nimpl Pool { fn len(&self) {} }\nfn caller(heap: Pin<&mut Unknown>) {\n    heap.len();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "heap.len",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        4,
    );
    assert_eq!(
        rust_shared_receiver_call("heap", "len", &r, &ctx, &SwiftMemo::default(), Some(3)),
        Some(None)
    );
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn u3_a_project_pin_keeps_its_own_shared_method_lookup() {
    let source = "struct Pin;\nimpl Pin { fn frobnicate(&self) {} }\nfn caller(heap: Pin) {\n    heap.frobnicate();\n}\n";
    let ctx = rust_project(&[("src/lib.rs", source)]);
    let r = uref(
        "caller",
        "heap.frobnicate",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        4,
    );
    assert!(rust_shared_receiver_call(
        "heap",
        "frobnicate",
        &r,
        &ctx,
        &SwiftMemo::default(),
        Some(3)
    )
    .flatten()
    .is_some());
}
