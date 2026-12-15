//! `extraction.test.ts` "Macro linkage" (four cases, fork f2b04c92 lines 12303-12915): a macro body's calls belong to the
//! macro's constant node, a use site joins the call chain, bare reads are references, predefined macros are skipped
//! and a macro's arguments keep their calls, and macros chain.

use ::shared_model::ExtractionResult;
use ::shared_model::NodeKind;

use extract_golden::named;
use crate::erlang_support::{extract_erlang, from_node};

/// `kind:name` for each reference the node with id `from` emitted.
fn refs_from(result: &ExtractionResult, from: Option<&str>) -> Vec<String> {
    from_node(result, from).iter().map(|r| format!("{}:{}", r.reference_kind, r.reference_name)).collect()
}

#[test]
fn a_macro_body_calls_belong_to_the_macro_and_a_function_like_use_site_links_to_it() {
    let code = r#"-module(m).
-export([do_thing/1]).

-define(LOG_AUDIT(Event), audit_logger:log(Event, ?MODULE)).

do_thing(X) ->
    ?LOG_AUDIT({thing, X}),
    ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    let log_audit = named(&result, NodeKind::Constant, "LOG_AUDIT").map(|n| n.id.as_str());
    let do_thing = named(&result, NodeKind::Function, "do_thing").map(|n| n.id.as_str());
    // The body's remote call belongs to the macro node, true exactly once.
    assert!(refs_from(&result, log_audit).contains(&"calls:audit_logger::log/2".to_string()), "{:?}", refs_from(&result, log_audit));
    // The use site joins the chain: do_thing calls LOG_AUDIT.
    assert!(refs_from(&result, do_thing).contains(&"calls:LOG_AUDIT".to_string()), "{:?}", refs_from(&result, do_thing));
}

#[test]
fn a_bare_macro_read_is_a_reference_and_never_a_call() {
    let code = r#"-module(m).
-export([wait/0]).

-define(TIMEOUT, 5000).

wait() ->
    receive after ?TIMEOUT -> ok end.
"#;
    let result = extract_erlang("src/m.erl", code);
    let refs: Vec<String> = result.unresolved_references.iter().map(|r| format!("{}:{}", r.reference_kind, r.reference_name)).collect();
    assert!(refs.contains(&"references:TIMEOUT".to_string()), "{refs:?}");
    assert!(!refs.contains(&"calls:TIMEOUT".to_string()), "{refs:?}");
}

#[test]
fn predefined_macros_are_skipped_and_macro_arguments_keep_their_calls() {
    let code = r#"-module(m).
-export([check/0]).

check() ->
    ?assertEqual(ok, prepare()),
    {?MODULE, ?LINE, ?FUNCTION_NAME}.

prepare() -> ok.
"#;
    let result = extract_erlang("src/m.erl", code);
    let refs: Vec<&str> = result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect();
    // The nested call in the macro's arguments still attributes to check/0.
    assert!(refs.contains(&"prepare/0"), "{refs:?}");
    // ?assertEqual is emitted even though this fixture supplies no macro definition.
    assert!(refs.contains(&"assertEqual"), "{refs:?}");
    // Predefined macros have no definition to link.
    for predefined in ["MODULE", "LINE", "FUNCTION_NAME"] {
        assert!(!refs.contains(&predefined), "{predefined}: {refs:?}");
    }
}

#[test]
fn macro_to_macro_uses_chain_through_the_constants() {
    let code = r#"-module(m).

-define(TARGET, target_fn()).
-define(ALIAS, ?TARGET).
"#;
    let result = extract_erlang("src/m.erl", code);
    let target = named(&result, NodeKind::Constant, "TARGET").map(|n| n.id.as_str());
    let alias = named(&result, NodeKind::Constant, "ALIAS").map(|n| n.id.as_str());
    assert!(refs_from(&result, target).contains(&"calls:target_fn/0".to_string()), "{:?}", refs_from(&result, target));
    assert!(refs_from(&result, alias).contains(&"references:TARGET".to_string()), "{:?}", refs_from(&result, alias));
}
