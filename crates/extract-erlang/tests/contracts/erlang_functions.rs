//! `extraction.test.ts` "Function extraction" (nine cases, fork f2b04c92 lines 12303-12915): clause merging, arity
//! identity, export flags, `-spec` and clause-header signatures, and doc comments.

use ::shared_model::NodeKind;

use extract_golden::named;
use crate::erlang_support::{extract_erlang, qualified, names, CALLS};

#[test]
fn export_flags_are_per_arity() {
    let code = "-module(m).\n-export([f/1]).\n\nf(X) -> X.\nf(X, Y) -> {X, Y}.\n";
    let result = extract_erlang("src/m.erl", code);
    assert_eq!(qualified(&result, "m::f/1").and_then(|n| n.is_exported), Some(true));
    assert_eq!(qualified(&result, "m::f/2").and_then(|n| n.is_exported), Some(false));
}

#[test]
fn a_spec_between_two_arities_attaches_to_the_arity_it_names() {
    let code = "-module(deleg).\n-export([header/2, header/3]).\n\nheader(Name, Req) ->\n    header(Name, Req, undefined).\n\n-spec header(binary(), map(), any()) -> any().\nheader(Name, Headers, Default) ->\n    maps:get(Name, Headers, Default).\n";
    let result = extract_erlang("src/deleg.erl", code);
    let h2 = qualified(&result, "deleg::header/2").expect("deleg::header/2");
    let h3 = qualified(&result, "deleg::header/3").expect("deleg::header/3");
    assert_eq!(h2.signature.as_deref(), Some("header(Name, Req)"));
    assert_eq!(h3.signature.as_deref(), Some("-spec header(binary(), map(), any()) -> any()."));
    assert_eq!((h2.start_line, h2.end_line), (4, 5));
    assert_eq!(h3.start_line, 8);
    // The delegation call carries the callee's arity: no self-loop.
    assert!(names(&result, CALLS).contains(&"header/3"), "{:?}", names(&result, CALLS));
}

#[test]
fn exported_functions_are_flagged_and_export_all_exports_every_function() {
    let code = "-module(m).\n-export([api/0]).\n\napi() -> internal().\ninternal() -> ok.\n";
    let result = extract_erlang("src/m.erl", code);
    assert_eq!(named(&result, NodeKind::Function, "api").and_then(|n| n.is_exported), Some(true));
    assert_eq!(named(&result, NodeKind::Function, "internal").and_then(|n| n.is_exported), Some(false));
    let all = extract_erlang("src/all.erl", "-module(all).\n-compile(export_all).\n\nanything() -> ok.\n");
    assert_eq!(named(&all, NodeKind::Function, "anything").and_then(|n| n.is_exported), Some(true));
}

#[test]
fn the_preceding_spec_is_the_signature_and_the_comment_above_it_the_docstring() {
    let code = "-module(m).\n\n%% Fetches a value by key.\n-spec fetch(binary()) -> {ok, term()} | not_found.\nfetch(Key) ->\n    lookup(Key).\n\nlookup(_K) -> not_found.\n";
    let result = extract_erlang("src/m.erl", code);
    let fetch = named(&result, NodeKind::Function, "fetch").expect("fetch");
    assert_eq!(fetch.signature.as_deref(), Some("-spec fetch(binary()) -> {ok, term()} | not_found."));
    assert_eq!(fetch.docstring.as_deref(), Some("Fetches a value by key."));
}

#[test]
fn without_a_spec_the_clause_header_is_the_signature() {
    let code = "-module(m).\n\nresize(W, H) when W > 0, H > 0 ->\n    {W, H}.\n";
    let result = extract_erlang("src/m.erl", code);
    assert_eq!(
        named(&result, NodeKind::Function, "resize").and_then(|n| n.signature.as_deref()),
        Some("resize(W, H) when W > 0, H > 0")
    );
}
