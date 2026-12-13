use super::*;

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
