// codechi:test rit
//! `extraction.test.ts` "Behaviour extraction" (two cases): `-behaviour` is an `implements` reference from the module,
//! and `-callback` declarations make no symbols.

use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, IMPLEMENTS};

#[test]
fn a_behaviour_attribute_emits_an_implements_reference() {
    let code = "-module(m).\n-behaviour(gen_server).\n\ninit(_) -> {ok, #{}}.\n";
    let result = extract_erlang("src/m.erl", code);
    let implements: Vec<&str> =
        result.unresolved_references.iter().filter(|r| r.reference_kind == IMPLEMENTS).map(|r| r.reference_name.as_str()).collect();
    assert_eq!(implements, ["gen_server"]);
}

#[test]
fn callback_declarations_create_no_function_symbols() {
    let code = "-module(b).\n\n-callback handle_thing(term()) -> ok.\n-callback init(list()) -> {ok, term()}.\n";
    let result = extract_erlang("src/b.erl", code);
    let functions = result.nodes.iter().filter(|n| n.kind == NodeKind::Function).count();
    assert_eq!(functions, 0, "{:?}", result.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>());
}
