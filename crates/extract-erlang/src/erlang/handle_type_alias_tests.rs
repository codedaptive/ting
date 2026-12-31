// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn type_alias_and_opaque_have_signatures_but_no_executable_body_references() {
    let result = run("-module(m). -type key() :: atom(). -opaque handle() :: reference().");
    assert_eq!(
        named(&result, "key").signature.as_deref(),
        Some("-type key() :: atom().")
    );
    assert_eq!(
        named(&result, "handle").signature.as_deref(),
        Some("-opaque handle() :: reference().")
    );
    assert!(references(&result, EdgeKind::Calls).is_empty());
}
