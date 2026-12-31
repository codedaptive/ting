// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn a_macro_argument_is_walked_and_predefined_macros_do_not_mint_references() {
    let result = run("-module(m). f() -> ?WRAP(inner()), {?MODULE, ?OTP_RELEASE}.");
    assert_eq!(references(&result, EdgeKind::Calls), ["WRAP", "inner/0"]);
    assert!(references(&result, EdgeKind::References).is_empty());
}
#[test]
fn every_record_access_form_references_the_record_not_its_fields() {
    let result = run("-module(m). f(X) -> {#r{x = 1}, X#r{x = 2}, #r.x, X#r.x}.");
    assert_eq!(
        references(&result, EdgeKind::References),
        ["r", "r", "r", "r"]
    );
}
