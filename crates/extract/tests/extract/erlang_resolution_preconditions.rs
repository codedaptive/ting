// codechi:test rit
//! The extraction side of the fork's resolution-level Erlang tests. Arity resolution (`__tests__/erlang-arity-resolution.test.ts`,
//! five fixtures), the behaviour-callback bridge (`__tests__/erlang-behaviour-synthesizer.test.ts`, four fixtures) and the
//! receiver-less `-import` call (`__tests__/solidity-erlang-call-scope.test.ts`, its Erlang half) assert edges, which
//! this request does not resolve. Each test here asserts what the extraction must hand to resolution: the arity-
//! qualified references, the export flags, the implements references, and the silence on dynamic targets. The fork's
//! fixtures are inline there; they are copied here unchanged, as the fork writes them.

use ::shared::ExtractionResult;
use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, from_node, named, names, qualified, CALLS, IMPLEMENTS, REFERENCES};

/// The call-reference names emitted from the node with id `from`.
fn calls_from<'a>(result: &'a ExtractionResult, from: Option<&str>) -> Vec<&'a str> {
    from_node(result, from).into_iter().filter(|r| r.reference_kind == CALLS).map(|r| r.reference_name.as_str()).collect()
}

fn id_of<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a str> {
    named(result, kind, name).map(|n| n.id.as_str())
}

// --- erlang-arity-resolution.test.ts -------------------------------------------------------------------------------

#[test]
fn arity_delegation_is_extracted_as_a_call_to_the_higher_arity_not_a_self_call() {
    let code = "-module(deleg).\n-export([header/2]).\n\nheader(Name, Req) ->\n    header(Name, Req, undefined).\n\n-spec header(binary(), map(), any()) -> any().\nheader(Name, Headers, Default) ->\n    maps:get(Name, Headers, Default).\n";
    let result = extract_erlang("src/deleg.erl", code);
    let header2 = id_of(&result, NodeKind::Function, "header");
    let from_two = calls_from(&result, header2);
    assert!(from_two.contains(&"header/3"), "{from_two:?}");
    assert!(!from_two.contains(&"header/2"), "{from_two:?}");
    assert!(qualified(&result, "deleg::header/3").is_some());
}

#[test]
fn a_remote_call_is_emitted_with_the_arity_written_at_the_call_site() {
    let store = "-module(store).\n-export([get/1, get/2]).\n\nget(K) -> get(K, undefined).\nget(K, Default) -> {K, Default}.\n";
    let client = "-module(client).\n-export([fetch/1, broken/1]).\n\nfetch(K) ->\n    store:get(K, nil).\n\nbroken(K) ->\n    store:get(K, nil, extra).\n";
    let store_result = extract_erlang("src/store.erl", store);
    assert!(qualified(&store_result, "store::get/1").is_some() && qualified(&store_result, "store::get/2").is_some());
    let result = extract_erlang("src/client.erl", client);
    assert!(calls_from(&result, id_of(&result, NodeKind::Function, "fetch")).contains(&"store::get/2"));
    // This fixture defines only get/1 and get/2; extraction still preserves the call's /3.
    assert!(calls_from(&result, id_of(&result, NodeKind::Function, "broken")).contains(&"store::get/3"));
}

#[test]
fn a_spawn_with_a_variable_argument_list_is_an_arity_less_module_function_reference() {
    let code = "-module(spawner).\n-export([go/1]).\n\ngo(Args) ->\n    erlang:spawn(single, work, Args),\n    erlang:spawn(multi, job, Args).\n";
    let result = extract_erlang("src/spawner.erl", code);
    let calls = calls_from(&result, id_of(&result, NodeKind::Function, "go"));
    // The argument list is a variable, so the reference names the function without an arity.
    assert!(calls.contains(&"single::work"), "{calls:?}");
    assert!(calls.contains(&"multi::job"), "{calls:?}");
    assert!(!calls.contains(&"single::work/1"), "{calls:?}");
}

#[test]
fn comments_inside_argument_lists_do_not_count_toward_arity() {
    let code = "-module(noted).\n-export([run/0, plain/2, spaced/2]).\n\nplain(X, Y) -> X + Y.\n\nspaced(X, % why this one is special\n       Y) ->\n    X * Y.\n\nrun() ->\n    A = plain( % leading note\n        1, 2),\n    B = plain(1, % separating note\n              2),\n    C = spaced(1, 2),\n    D = erlang:spawn(noted, plain, [1, % note inside the MFA list\n                                    2]),\n    {A, B, C, D}.\n";
    let result = extract_erlang("src/noted.erl", code);
    let calls = calls_from(&result, id_of(&result, NodeKind::Function, "run"));
    assert!(calls.contains(&"plain/2"), "{calls:?}");
    assert!(calls.contains(&"spaced/2"), "{calls:?}");
    assert!(calls.contains(&"noted::plain/2"), "{calls:?}");
    let phantom: Vec<&str> = calls.iter().copied().filter(|c| (c.starts_with("plain/") || c.starts_with("spaced/")) && !c.ends_with("/2")).collect();
    assert!(phantom.is_empty(), "{phantom:?}");
}

#[test]
fn a_fun_reference_carries_the_written_arity_of_a_remote_function() {
    let code = "-module(user_m).\n-export([run/1]).\n\nrun(L) ->\n    lists:map(fun lib_m:bump/1, L).\n";
    let result = extract_erlang("src/user_m.erl", code);
    let refs: Vec<&str> = from_node(&result, id_of(&result, NodeKind::Function, "run"))
        .into_iter()
        .filter(|r| r.reference_kind == REFERENCES)
        .map(|r| r.reference_name.as_str())
        .collect();
    assert_eq!(refs, ["lib_m::bump/1"]);
}

// --- erlang-behaviour-synthesizer.test.ts --------------------------------------------------------------------------

#[test]
fn a_behaviour_module_declares_callbacks_and_a_dynamic_dispatch_site_is_silent() {
    let behaviour = "-module(worker_behaviour).\n\n-callback handle_thing(Arg :: term()) -> ok | {error, term()}.\n-callback init(list()) -> {ok, term()}.\n\n-export([dispatch/2]).\n\ndispatch(Mod, Arg) ->\n    Mod:handle_thing(Arg).\n";
    let result = extract_erlang("src/worker_behaviour.erl", behaviour);
    let functions: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Function).map(|n| n.name.as_str()).collect();
    assert_eq!(functions, ["dispatch"]);
    assert!(calls_from(&result, id_of(&result, NodeKind::Function, "dispatch")).is_empty());
}

#[test]
fn an_implementer_declares_its_behaviour_and_exports_the_callbacks() {
    let worker_a = "-module(worker_a).\n-behaviour(worker_behaviour).\n-export([handle_thing/1, init/1]).\n\nhandle_thing(X) -> {ok, X}.\ninit(_) -> {ok, state}.\n";
    let result = extract_erlang("src/worker_a.erl", worker_a);
    assert_eq!(names(&result, IMPLEMENTS), ["worker_behaviour"]);
    assert_eq!(qualified(&result, "worker_a::handle_thing/1").and_then(|n| n.is_exported), Some(true));
    assert_eq!(qualified(&result, "worker_a::init/1").and_then(|n| n.is_exported), Some(true));
}

#[test]
fn an_arity_mismatched_or_self_module_dispatch_leaves_only_the_named_arity_for_the_bare_self_call() {
    let runner = "-module(runner).\n-export([run/2, wrong/2, self_call/1]).\n\nrun(Mod, Arg) ->\n    Mod:handle_thing(Arg).\n\nwrong(Mod, Arg) ->\n    Mod:handle_thing(Arg, extra).\n\nself_call(X) ->\n    ?MODULE:handle_thing(X).\n";
    let result = extract_erlang("src/runner.erl", runner);
    let wrong = calls_from(&result, id_of(&result, NodeKind::Function, "wrong"));
    assert!(wrong.is_empty(), "{wrong:?}");
    // ?MODULE:fn(X) emits the bare name with its arity for resolution, without a module qualifier.
    assert_eq!(calls_from(&result, id_of(&result, NodeKind::Function, "self_call")), ["handle_thing/1"]);
}

#[test]
fn a_module_that_exports_a_callback_without_declaring_the_behaviour_has_no_implements_reference() {
    let freeloader = "-module(freeloader).\n-export([handle_thing/1]).\n\nhandle_thing(X) -> X.\n";
    let result = extract_erlang("src/freeloader.erl", freeloader);
    assert!(names(&result, IMPLEMENTS).is_empty(), "{:?}", names(&result, IMPLEMENTS));
    assert_eq!(qualified(&result, "freeloader::handle_thing/1").and_then(|n| n.is_exported), Some(true));
}

#[test]
fn two_behaviours_declaring_one_callback_leave_their_dispatch_site_silent() {
    let left = "-module(left_behaviour).\n\n-callback common_cb(term()) -> ok.\n";
    let right = "-module(right_behaviour).\n\n-callback common_cb(term()) -> ok.\n";
    let impl_left = "-module(impl_left).\n-behaviour(left_behaviour).\n-export([common_cb/1]).\n\ncommon_cb(X) -> X.\n";
    let caller = "-module(caller).\n-export([go/2]).\n\ngo(Mod, X) ->\n    Mod:common_cb(X).\n";
    for (path, source) in [("src/left_behaviour.erl", left), ("src/right_behaviour.erl", right)] {
        let result = extract_erlang(path, source);
        assert!(result.nodes.iter().all(|n| n.kind != NodeKind::Function), "{path}: callbacks made symbols");
    }
    assert_eq!(names(&extract_erlang("src/impl_left.erl", impl_left), IMPLEMENTS), ["left_behaviour"]);
    let caller_result = extract_erlang("src/caller.erl", caller);
    assert!(calls_from(&caller_result, id_of(&caller_result, NodeKind::Function, "go")).is_empty());
}

#[test]
fn an_exported_callback_is_exported_and_a_non_exported_one_is_not() {
    let public_impl = "-module(public_impl).\n-behaviour(hook_behaviour).\n-export([on_event/1]).\n\non_event(Ev) -> {seen, Ev}.\n";
    let private_impl = "-module(private_impl).\n-behaviour(hook_behaviour).\n-export([start/0]).\n\nstart() -> ok.\n\non_event(_Ev) -> ok.\n";
    let public = extract_erlang("src/public_impl.erl", public_impl);
    assert_eq!(qualified(&public, "public_impl::on_event/1").and_then(|n| n.is_exported), Some(true));
    let private = extract_erlang("src/private_impl.erl", private_impl);
    assert_eq!(qualified(&private, "private_impl::on_event/1").and_then(|n| n.is_exported), Some(false));
    assert_eq!(names(&private, IMPLEMENTS), ["hook_behaviour"]);
}

#[test]
fn a_dispatch_site_with_a_binary_literal_argument_emits_no_call() {
    let codec = "-module(codec_behaviour).\n\n-callback decode(binary(), list()) -> term().\n\n-export([run/3]).\n\nrun(Mod, Bin, Opts) ->\n    Mod:decode(Bin, Opts).\n";
    let probe = "-module(probe).\n-export([go/1]).\n\ngo(Mod) ->\n    Mod:decode(<<1,2,3>>, []).\n";
    let codec_result = extract_erlang("src/codec_behaviour.erl", codec);
    assert!(calls_from(&codec_result, id_of(&codec_result, NodeKind::Function, "run")).is_empty());
    let result = extract_erlang("src/probe.erl", probe);
    assert!(calls_from(&result, id_of(&result, NodeKind::Function, "go")).is_empty());
}

// --- solidity-erlang-call-scope.test.ts (Erlang half) --------------------------------------------------------------

#[test]
fn an_import_attribute_names_the_module_and_a_bare_call_carries_its_arity() {
    let code = "-module(static_handler_SUITE).\n-export([etag/1]).\n-import(req_SUITE, [do_get/3]).\n\netag(Config) -> do_get(\"/etag\", [], Config).\n";
    let result = extract_erlang("test/static_handler_SUITE.erl", code);
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Import && n.name == "req_SUITE"));
    assert_eq!(calls_from(&result, id_of(&result, NodeKind::Function, "etag")), ["do_get/3"]);
}
