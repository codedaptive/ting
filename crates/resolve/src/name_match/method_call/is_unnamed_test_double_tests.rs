// codechi:test rit
//! A test double's method nothing at the call names.

use super::is_unnamed_test_double::is_unnamed_test_double;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn check(owner: &str, receiver: &str, caller_text: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a/Use.swift", caller_text);
    let m = node(
        "m",
        NodeKind::Method,
        "json",
        &format!("{owner}::json"),
        "t/D.swift",
        Language::Swift,
        1,
    );
    let r = uref(
        "c",
        "resp.json",
        EdgeKind::Calls.into(),
        "a/Use.swift",
        Language::Swift,
        1,
    );
    is_unnamed_test_double(&m, receiver, &r, &ctx)
}

#[test]
fn a_doubles_method_from_a_call_that_never_names_it() {
    assert!(check("MockedResponse", "resp", "resp.json()"));
}

#[test]
fn named_by_the_receiver_or_the_file_or_no_double() {
    assert!(!check("MockedResponse", "mockResp", "x"));
    assert!(!check("MockedResponse", "resp", "let r = MockedResponse()"));
    assert!(!check("Response", "resp", "resp.json()"));
}
