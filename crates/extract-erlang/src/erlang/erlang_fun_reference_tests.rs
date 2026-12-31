// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn fun_values_carry_written_arity_without_counting_as_invocations() {
    let result = run("-module(m). f() -> {fun local/2, fun other:remote/3}.");
    assert_eq!(
        references(&result, EdgeKind::References),
        ["local/2", "other::remote/3"]
    );
    assert!(references(&result, EdgeKind::Calls).is_empty());
}
