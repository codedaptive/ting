// codechi:test rit
//! Test-only Erlang call-branch guards on the Erlang extractor's own grammar (recovery U3). Each expectation is the
//! pinned name from f2b04c92 src/extraction/tree-sitter.ts: the Erlang block of extractCall (5407-5580) and
//! resolveErlangGenServerTarget (5241-5281). These pin rows the earlier Erlang tests leave open; each is expected to
//! pass today, so each is a guard.

use crate::erlang::ErlangExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;

fn erlang(source: &str) -> ExtractionResult {
    extract_tree_sitter("src/m.erl", source, &ErlangExtractor::default())
}

fn names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// Pinned (extractCall 5457-5474, resolveErlangGenServerTarget 5243-5247 and 5279-5280): a cast to a bare atom routes
// to that module's handle_cast/2; a variable target is a runtime pid and stays silent; a macro defined as an atom
// routes to the atom's handle_call/3.
#[test]
fn guard_recovery_u3_erlang_gen_server_targets_route_casts_calls_and_atom_macros() {
    let result = erlang(
        "-module(m). -define(SRV, srv). f(Pid) -> gen_server:cast(srv, x), gen_server:call(Pid, x), gen_server:call(?SRV, x).",
    );
    assert_eq!(
        names(&result, EdgeKind::Calls),
        [
            "gen_server::cast/2",
            "srv::handle_cast/2",
            "gen_server::call/2",
            "gen_server::call/2",
            "srv::handle_call/3"
        ]
    );
}

// Pinned (extractCall 5545-5566): a bare macro read with no arguments is a `references` edge to the macro, while the
// predefined `?MODULE` used as an argument names nothing.
#[test]
fn guard_recovery_u3_erlang_bare_macro_read_is_a_reference() {
    let result = erlang("-module(m). f() -> ?TIMEOUT, ?MODULE.");
    assert_eq!(names(&result, EdgeKind::References), ["TIMEOUT"]);
}

// Pinned (extractCall 5487-5517): a spawn whose module is `?MODULE` names the local function with the literal list's
// arity, `work/1`, after the spawn call itself.
#[test]
fn guard_recovery_u3_erlang_spawn_of_the_own_module_names_the_local_function() {
    let result = erlang("-module(m). f(A) -> spawn_link(?MODULE, work, [A]).");
    assert_eq!(names(&result, EdgeKind::Calls), ["spawn_link/3", "work/1"]);
}

// Pinned (extractCall 5521-5531): an external fun with a variable module has no static target and references nothing;
// a local fun value references its written arity.
#[test]
fn guard_recovery_u3_erlang_fun_with_a_variable_module_references_nothing() {
    let result = erlang("-module(m). f(M) -> {fun M:g/1, fun g/1}.");
    assert_eq!(names(&result, EdgeKind::References), ["g/1"]);
}
