// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn send_request_uses_handle_call_and_self_target_uses_the_file_basename() {
    let result =
        run("-module(different). -define(S, ?MODULE). f() -> gen_server:send_request(?S, msg).");
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["gen_server::send_request/2", "m::handle_call/3"]
    );
}

// Pinned (f2b04c92 src/extraction/tree-sitter.ts:5279): the self-macro set is checked before the atom map,
// so a name defined both as ?MODULE and as an atom resolves to the own module.
#[test]
fn recovery_u3_self_macro_wins_over_a_later_atom_macro_of_the_same_name() {
    let result = run(
        "-module(different). -define(S, ?MODULE). -define(S, other). f() -> gen_server:send_request(?S, msg).",
    );
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["gen_server::send_request/2", "m::handle_call/3"]
    );
}

// Pair case for the same pinned rule with the definitions reversed: the own module wins in this order too.
// Expected status is taken from the record, not assumed here.
#[test]
fn recovery_u3_self_macro_wins_when_the_atom_macro_is_defined_first() {
    let result = run(
        "-module(different). -define(S, other). -define(S, ?MODULE). f() -> gen_server:send_request(?S, msg).",
    );
    assert_eq!(
        references(&result, EdgeKind::Calls),
        ["gen_server::send_request/2", "m::handle_call/3"]
    );
}
