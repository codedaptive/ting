use crate::*;

#[test]
fn a_macro_argument_is_walked_and_predefined_macros_do_not_mint_references() {
    let result = run("-module(m). f() -> ?WRAP(inner()), {?MODULE, ?OTP_RELEASE}.");
    assert_eq!(references(&result, EdgeKind::Calls), ["WRAP", "inner/0"]);
    assert!(references(&result, EdgeKind::References).is_empty());
}

#[test]
fn every_record_access_form_references_the_record_not_its_fields() {
    let result = run("-module(m). f(X) -> {#r{x = 1}, X#r{x = 2}, #r.x, X#r.x}.");
    assert_eq!(references(&result, EdgeKind::References), ["r", "r", "r", "r"]);
}

#[test]
fn fun_values_carry_written_arity_without_counting_as_invocations() {
    let result = run("-module(m). f() -> {fun local/2, fun other:remote/3}.");
    assert_eq!(references(&result, EdgeKind::References), ["local/2", "other::remote/3"]);
    assert!(references(&result, EdgeKind::Calls).is_empty());
}

#[test]
fn quoted_atoms_and_self_module_are_static_but_variable_modules_are_silent() {
    let result = run("-module(m). f(Mod, F) -> 'other':'go'(1), ?MODULE:local(), Mod:dynamic(), F().");
    assert_eq!(references(&result, EdgeKind::Calls), ["other::go/1", "local/0"]);
}

#[test]
fn static_lists_count_only_noncomments_and_dynamic_lists_leave_the_target_arity_unset() {
    let result = run("-module(m). f(Args) -> spawn(other, work, [1, % note\n 2]), apply(other, work, Args).");
    assert_eq!(references(&result, EdgeKind::Calls), ["spawn/3", "other::work/2", "apply/3", "other::work"]);
}

#[test]
fn the_first_static_adjacent_pair_is_used_even_in_a_node_prefixed_rpc_call() {
    // The pinned walker deliberately takes the first pair rather than interpreting each OTP function signature.
    let result = run("-module(m). f() -> rpc:call(node_atom, module_atom, function_atom, []).");
    assert_eq!(references(&result, EdgeKind::Calls), ["rpc::call/4", "node_atom::module_atom"]);
}

#[test]
fn send_request_uses_handle_call_and_self_target_uses_the_file_basename() {
    let result = run("-module(different). -define(S, ?MODULE). f() -> gen_server:send_request(?S, msg).");
    assert_eq!(references(&result, EdgeKind::Calls), ["gen_server::send_request/2", "m::handle_call/3"]);
}

#[test]
fn gen_server_targets_route_casts_calls_and_atom_macros() {
    let result = run(
        "-module(m). -define(SRV, srv). f(Pid) -> gen_server:cast(srv, x), gen_server:call(Pid, x), gen_server:call(?SRV, x).",
    );
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["gen_server::cast/2", "srv::handle_cast/2", "gen_server::call/2", "gen_server::call/2", "srv::handle_call/3"]
    );
}

#[test]
fn bare_macro_read_is_a_reference() {
    let result = run("-module(m). f() -> ?TIMEOUT, ?MODULE.");
    assert_eq!(references(&result, EdgeKind::References), ["TIMEOUT"]);
}

#[test]
fn spawn_of_the_own_module_names_the_local_function() {
    let result = run("-module(m). f(A) -> spawn_link(?MODULE, work, [A]).");
    assert_eq!(references(&result, EdgeKind::Calls), ["spawn_link/3", "work/1"]);
}

#[test]
fn fun_with_a_variable_module_references_nothing() {
    let result = run("-module(m). f(M) -> {fun M:g/1, fun g/1}.");
    assert_eq!(references(&result, EdgeKind::References), ["g/1"]);
}
