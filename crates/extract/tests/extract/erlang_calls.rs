// codechi:test rit
//! `extraction.test.ts` "Call extraction" (twelve cases, fork f2b04c92 lines 12303-12915): local calls bare with their
//! arity, remote calls module-qualified, `fun` references, gen_server dispatch, the spawn and apply family, `?MODULE`
//! calls, records in bodies, and calls from every clause.

use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, from_node, named, names, qualified, CALLS, REFERENCES};

#[test]
fn local_calls_are_bare_with_arity_and_remote_calls_module_qualified() {
    let code = r#"-module(m).
-export([run/1]).

run(X) ->
    Y = prepare(X),
    other_mod:process(Y).

prepare(X) -> X.
"#;
    let result = extract_erlang("src/m.erl", code);
    let calls = names(&result, CALLS);
    // `mod:fn(...)` is emitted as `mod::fn/arity`, the shape every function's qualified name has (#1610).
    assert!(calls.contains(&"prepare/1"), "{calls:?}");
    assert!(calls.contains(&"other_mod::process/1"), "{calls:?}");
}

#[test]
fn fun_references_and_static_mfa_lists_carry_the_written_arity() {
    let code = r#"-module(m).
-export([go/0]).

go() ->
    lists:map(fun bump/1, [1]),
    Prod = fun other_mod:produce/2,
    proc_lib:spawn_link(?MODULE, work, [a, b]),
    Prod.

bump(X) -> X + 1.
work(_A, _B) -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    assert!(names(&result, REFERENCES).contains(&"bump/1"), "{:?}", names(&result, REFERENCES));
    assert!(names(&result, REFERENCES).contains(&"other_mod::produce/2"), "{:?}", names(&result, REFERENCES));
    assert!(names(&result, CALLS).contains(&"work/2"), "{:?}", names(&result, CALLS));
}

#[test]
fn dynamic_dispatch_through_a_variable_module_or_fun_emits_no_call() {
    let code = r#"-module(m).
-export([run/2]).

run(Mod, F) ->
    Mod:handle(x),
    F(y).
"#;
    let result = extract_erlang("src/m.erl", code);
    let calls = names(&result, CALLS);
    assert!(!calls.iter().any(|c| c.starts_with("handle")), "{calls:?}");
    assert!(!calls.iter().any(|c| c.starts_with("Mod::")), "{calls:?}");
    assert!(!calls.iter().any(|c| *c == "F" || c.starts_with("F/")), "{calls:?}");
}

#[test]
fn gen_server_self_calls_connect_to_the_module_handlers_at_otp_arities() {
    let code = r#"-module(kv_store).
-behaviour(gen_server).
-export([get/1, put/2, drop/1]).
-export([init/1, handle_call/3, handle_cast/2]).

-define(SERVER, ?MODULE).

get(Key) ->
    gen_server:call(?SERVER, {get, Key}).

put(Key, Value) ->
    gen_server:cast(?MODULE, {put, Key, Value}).

drop(Key) ->
    gen_server:call(kv_store, {drop, Key}).

init(_) -> {ok, #{}}.
handle_call({get, K}, _From, S) -> {reply, maps:find(K, S), S};
handle_call({drop, K}, _From, S) -> {reply, ok, maps:remove(K, S)}.
handle_cast({put, K, V}, S) -> {noreply, maps:put(K, V, S)}.
"#;
    let result = extract_erlang("src/kv_store.erl", code);
    let calls = names(&result, CALLS);
    // ?SERVER (defined as ?MODULE), ?MODULE and the module's own atom all count as self.
    assert_eq!(calls.iter().filter(|c| **c == "kv_store::handle_call/3").count(), 2, "{calls:?}");
    assert!(calls.contains(&"kv_store::handle_cast/2"), "{calls:?}");
}

#[test]
fn gen_server_calls_reach_a_registered_name_module_directly_or_through_an_atom_macro() {
    let code = r#"-module(kv_client).
-export([fetch/1, evict/1]).

-define(STORE, kv_store).

fetch(Key) ->
    gen_server:call(kv_store, {get, Key}).

evict(Key) ->
    gen_server:cast(?STORE, {evict, Key}).
"#;
    let result = extract_erlang("src/kv_client.erl", code);
    let calls = names(&result, CALLS);
    assert!(calls.contains(&"kv_store::handle_call/3"), "{calls:?}");
    assert!(calls.contains(&"kv_store::handle_cast/2"), "{calls:?}");
}

#[test]
fn gen_server_calls_with_dynamic_targets_connect_to_no_handler() {
    let code = r#"-module(m).
-export([go/2]).

go(Pid, Msg) ->
    gen_server:call(Pid, Msg),
    gen_server:cast({global, some_name}, Msg),
    gen_server:call({some_name, node()}, Msg).
"#;
    let result = extract_erlang("src/m.erl", code);
    let handlers: Vec<&str> =
        names(&result, CALLS).into_iter().filter(|c| c.contains("handle_call") || c.contains("handle_cast")).collect();
    assert!(handlers.is_empty(), "{handlers:?}");
}

#[test]
fn static_mfa_arguments_of_the_spawn_and_apply_family_become_call_refs() {
    let code = r#"-module(m).
-export([boot/2]).

boot(Req, Env) ->
    Pid = proc_lib:spawn_link(?MODULE, request_process, [Req, Env]),
    spawn(?MODULE, monitor_loop, [Pid]),
    apply(other_mod, handle, [Req]),
    timer:apply_after(500, other_mod, tick, []),
    Pid.

request_process(_R, _E) -> ok.
monitor_loop(_P) -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    let calls = names(&result, CALLS);
    assert!(calls.contains(&"request_process/2"), "{calls:?}");
    assert!(calls.contains(&"monitor_loop/1"), "{calls:?}");
    assert!(calls.contains(&"other_mod::handle/1"), "{calls:?}");
    assert!(calls.contains(&"other_mod::tick/0"), "{calls:?}");
}

#[test]
fn dynamic_spawn_and_apply_stay_silent_but_a_fun_body_is_still_walked() {
    let code = r#"-module(m).
-export([go/3]).

go(M, F, A) ->
    spawn(M, F, A),
    spawn(fun() -> helper() end),
    apply(M, F, A).

helper() -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    let calls = names(&result, CALLS);
    assert!(calls.contains(&"helper/0"), "{calls:?}");
    let phantom: Vec<&str> = calls.iter().copied().filter(|c| !["spawn/3", "spawn/1", "apply/3", "helper/0"].contains(c)).collect();
    assert!(phantom.is_empty(), "{phantom:?}");
}

#[test]
fn module_qualified_calls_to_the_own_module_are_local_calls() {
    let code = r#"-module(m).
-export([kick/0]).

kick() ->
    ?MODULE:work().

work() -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    assert!(names(&result, CALLS).contains(&"work/0"), "{:?}", names(&result, CALLS));
}

#[test]
fn fun_name_arity_values_are_function_references() {
    let code = r#"-module(m).
-export([wire/1]).

wire(Pids) ->
    lists:foreach(fun notify/1, Pids),
    lists:map(fun m:notify/1, Pids).

notify(_P) -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    let refs = names(&result, REFERENCES);
    assert!(refs.contains(&"notify/1"), "{refs:?}");
    assert!(refs.contains(&"m::notify/1"), "{refs:?}");
}

#[test]
fn records_used_in_bodies_and_argument_patterns_are_references() {
    let code = r#"-module(m).
-export([mk/1, get_id/1]).

-record(req, {id, payload}).

mk(Id) -> #req{id = Id}.
get_id(#req{id = Id}) -> Id.
"#;
    let result = extract_erlang("src/m.erl", code);
    let uses = names(&result, REFERENCES).into_iter().filter(|r| *r == "req").count();
    assert!(uses >= 2, "record uses: {uses}");
    assert!(named(&result, NodeKind::Struct, "req").is_some());
}

#[test]
fn calls_from_every_clause_of_a_multi_clause_function_belong_to_that_function() {
    let code = r#"-module(m).
-export([handle/1]).

handle({a, X}) ->
    first(X);
handle({b, X}) ->
    second(X).

first(X) -> X.
second(X) -> X.
"#;
    let result = extract_erlang("src/m.erl", code);
    let handle = named(&result, NodeKind::Function, "handle").expect("handle");
    let calls: Vec<&str> = from_node(&result, Some(handle.id.as_str()))
        .into_iter()
        .filter(|r| r.reference_kind == CALLS)
        .map(|r| r.reference_name.as_str())
        .collect();
    assert!(calls.contains(&"first/1"), "{calls:?}");
    assert!(calls.contains(&"second/1"), "{calls:?}");
    assert!(qualified(&result, "m::handle/1").is_some());
}
