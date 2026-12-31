// codechi:test zut
use super::test_support::*;

#[test]
fn replacement_call_and_use_site_have_different_owners() {
    let result = run("-module(m). -define(M(X), other:go(X)). f() -> ?M(1).");
    let macro_id = &named(&result, "M").id;
    let function_id = &named(&result, "f").id;
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .map(|r| (&r.from_node_id, r.reference_name.as_str()))
        .collect();
    assert_eq!(refs, [(macro_id, "other::go/1"), (function_id, "M")]);
}
