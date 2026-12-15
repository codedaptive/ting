//! The names and export flags that resolution receives from each Erlang file.

use shared_model::{ExtractionResult, NodeKind};

use crate::erlang_support::{extract_erlang, from_node, names, qualified, CALLS, IMPLEMENTS};

/// Require the caller to exist even when it should emit no calls.
fn calls_from<'a>(result: &'a ExtractionResult, caller: &str) -> Vec<&'a str> {
    let node = qualified(result, caller).unwrap_or_else(|| panic!("missing {caller}"));
    from_node(result, Some(&node.id))
        .into_iter()
        .filter(|r| r.reference_kind == CALLS)
        .map(|r| r.reference_name.as_str())
        .collect()
}

#[test]
fn arity_delegation_is_extracted_as_a_call_to_the_higher_arity_not_a_self_call() {
    let code = "-module(deleg).
-export([header/2]).
header(Name, Req) -> header(Name, Req, undefined).
-spec header(binary(), map(), any()) -> any().
header(Name, Headers, Default) -> maps:get(Name, Headers, Default).";
    let result = extract_erlang("src/deleg.erl", code);
    assert_eq!(calls_from(&result, "deleg::header/2"), ["header/3"]);
    assert!(qualified(&result, "deleg::header/3").is_some());
}

#[test]
fn a_remote_call_is_emitted_with_the_arity_written_at_the_call_site() {
    let store = "-module(store).
-export([get/1, get/2]).
get(K) -> get(K, undefined).
get(K, Default) -> {K, Default}.";
    let store_result = extract_erlang("src/store.erl", store);
    assert!(qualified(&store_result, "store::get/1").is_some());
    assert!(qualified(&store_result, "store::get/2").is_some());

    let client = "-module(client).
-export([fetch/1, broken/1]).
fetch(K) -> store:get(K, nil).
broken(K) -> store:get(K, nil, extra).";
    let result = extract_erlang("src/client.erl", client);
    assert_eq!(calls_from(&result, "client::fetch/1"), ["store::get/2"]);
    assert_eq!(calls_from(&result, "client::broken/1"), ["store::get/3"]);
}

#[test]
fn a_spawn_with_a_variable_argument_list_is_an_arity_less_module_function_reference() {
    let code = "-module(spawner).
-export([go/1]).
go(Args) ->
    erlang:spawn(single, work, Args),
    erlang:spawn(multi, job, Args).";
    let result = extract_erlang("src/spawner.erl", code);
    assert_eq!(calls_from(&result, "spawner::go/1"),
        ["erlang::spawn/3", "single::work", "erlang::spawn/3", "multi::job"]);
}

#[test]
fn comments_inside_argument_lists_do_not_count_toward_arity() {
    let code = "-module(noted).
-export([run/0, plain/2, spaced/2]).
plain(X, Y) -> X + Y.
spaced(X, % parameter
       Y) -> X * Y.
run() ->
    A = plain( % leading note
        1, 2),
    B = plain(1, % separating note
              2),
    C = spaced(1, 2),
    D = erlang:spawn(noted, plain, [1, % inside the MFA list
                                    2]),
    {A, B, C, D}.";
    let result = extract_erlang("src/noted.erl", code);
    assert!(qualified(&result, "noted::spaced/2").is_some());
    assert_eq!(calls_from(&result, "noted::run/0"),
        ["plain/2", "plain/2", "spaced/2", "erlang::spawn/3", "noted::plain/2"]);
}

#[test]
fn an_arity_mismatched_or_self_module_dispatch_leaves_only_the_named_arity_for_the_bare_self_call() {
    let code = "-module(runner).
-export([run/2, wrong/2, self_call/1]).
run(Mod, Arg) -> Mod:handle_thing(Arg).
wrong(Mod, Arg) -> Mod:handle_thing(Arg, extra).
self_call(X) -> ?MODULE:handle_thing(X).";
    let result = extract_erlang("src/runner.erl", code);
    assert!(calls_from(&result, "runner::run/2").is_empty());
    assert!(calls_from(&result, "runner::wrong/2").is_empty());
    assert_eq!(calls_from(&result, "runner::self_call/1"), ["handle_thing/1"]);
}

#[test]
fn a_module_that_exports_a_callback_without_declaring_the_behaviour_has_no_implements_reference() {
    let code = "-module(freeloader).\n-export([handle_thing/1]).\nhandle_thing(X) -> X.";
    let result = extract_erlang("src/freeloader.erl", code);
    assert!(names(&result, IMPLEMENTS).is_empty());
    assert_eq!(qualified(&result, "freeloader::handle_thing/1").unwrap().is_exported, Some(true));
}

#[test]
fn an_exported_callback_is_exported_and_a_non_exported_one_is_not() {
    for (module, export, expected) in [("public_impl", "on_event/1", true), ("private_impl", "start/0", false)] {
        let code = format!("-module({module}).
-behaviour(hook_behaviour).
-export([{export}]).
start() -> ok.
on_event(Ev) -> {{seen, Ev}}.");
        let result = extract_erlang(&format!("src/{module}.erl"), &code);
        assert_eq!(names(&result, IMPLEMENTS), ["hook_behaviour"]);
        let callback = qualified(&result, &format!("{module}::on_event/1")).unwrap();
        assert_eq!(callback.is_exported, Some(expected));
    }
}

#[test]
fn a_dispatch_site_with_a_binary_literal_argument_emits_no_call() {
    let codec = "-module(codec_behaviour).
-callback decode(binary(), list()) -> term().
-export([run/3]).
run(Mod, Bin, Opts) -> Mod:decode(Bin, Opts).";
    let result = extract_erlang("src/codec_behaviour.erl", codec);
    let functions: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    assert_eq!(functions, ["run"]);
    assert!(calls_from(&result, "codec_behaviour::run/3").is_empty());

    let probe = "-module(probe).\n-export([go/1]).\ngo(Mod) -> Mod:decode(<<1,2,3>>, []).";
    let result = extract_erlang("src/probe.erl", probe);
    assert!(calls_from(&result, "probe::go/1").is_empty());
}

#[test]
fn an_import_attribute_names_the_module_and_a_bare_call_carries_its_arity() {
    let code = "-module(static_handler_SUITE).
-export([etag/1]).
-import(req_SUITE, [do_get/3]).
etag(Config) -> do_get(\"/etag\", [], Config).";
    let result = extract_erlang("test/static_handler_SUITE.erl", code);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Import && n.name == "req_SUITE"));
    assert_eq!(calls_from(&result, "static_handler_SUITE::etag/1"), ["do_get/3"]);
}
