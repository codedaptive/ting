// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn static_lists_count_only_noncomments_and_dynamic_lists_leave_the_target_arity_unset() {
    let result = run(
        "-module(m). f(Args) -> spawn(other, work, [1, % note\n 2]), apply(other, work, Args).",
    );
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["spawn/3", "other::work/2", "apply/3", "other::work"]
    );
}
#[test]
fn the_first_static_adjacent_pair_is_used_even_in_a_node_prefixed_rpc_call() {
    // The pinned walker deliberately takes the first pair rather than interpreting each OTP function signature.
    let result = run("-module(m). f() -> rpc:call(node_atom, module_atom, function_atom, []).");
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["rpc::call/4", "node_atom::module_atom"]
    );
}
