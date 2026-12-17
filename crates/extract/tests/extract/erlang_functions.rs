// codechi:test rit
//! `extraction.test.ts` "Function extraction" (nine cases, fork f2b04c92 lines 12303-12915): clause merging, arity
//! identity, export flags, `-spec` and clause-header signatures, and doc comments.

use ::shared::Language;
use ::shared::NodeKind;

use crate::erlang_support::{extract_erlang, named, qualified, names, CALLS};

fn functions<'a>(result: &'a ::shared::ExtractionResult, name: &str) -> Vec<&'a ::shared::Node> {
    result.nodes.iter().filter(|n| n.kind == NodeKind::Function && n.name == name).collect()
}

#[test]
fn multi_clause_functions_merge_into_one_node_spanning_all_clauses() {
    let code = "-module(m).\n-export([classify/1]).\n\nclassify(X) when is_atom(X) ->\n    atom;\nclassify(X) when is_binary(X) ->\n    binary;\nclassify(_X) ->\n    other.\n";
    let result = extract_erlang("src/m.erl", code);
    let fns = functions(&result, "classify");
    assert_eq!(fns.len(), 1);
    assert_eq!((fns[0].start_line, fns[0].end_line), (4, 9));
    assert_eq!(fns[0].language, Language::Erlang);
}

#[test]
fn functions_are_qualified_with_the_module_namespace_and_arity() {
    let code = "-module(my_server).\n-export([start/0]).\n\nstart() -> ok.\nhelper() -> ok.\n";
    let result = extract_erlang("src/my_server.erl", code);
    assert_eq!(named(&result, NodeKind::Namespace, "my_server").map(|n| n.name.as_str()), Some("my_server"));
    // Arity is part of an Erlang function's identity: the qualified name carries it (#1610).
    assert_eq!(named(&result, NodeKind::Function, "start").map(|n| n.qualified_name.as_str()), Some("my_server::start/0"));
}

#[test]
fn same_name_different_arity_functions_are_separate_nodes() {
    let code = "-module(gap).\n-export([f/1, f/2]).\n\nf(X)    -> X + 1.\nf(X, Y) -> X + Y.\n";
    let result = extract_erlang("src/gap.erl", code);
    let fns = functions(&result, "f");
    assert_eq!(fns.len(), 2);
    let mut qualified_names: Vec<&str> = fns.iter().map(|n| n.qualified_name.as_str()).collect();
    qualified_names.sort();
    assert_eq!(qualified_names, ["gap::f/1", "gap::f/2"]);
    let f1 = qualified(&result, "gap::f/1").expect("gap::f/1");
    let f2 = qualified(&result, "gap::f/2").expect("gap::f/2");
    assert_eq!((f1.start_line, f1.end_line), (4, 4));
    assert_eq!((f2.start_line, f2.end_line), (5, 5));
    assert_eq!(f1.signature.as_deref(), Some("f(X)"));
    assert_eq!(f2.signature.as_deref(), Some("f(X, Y)"));
}

#[test]
fn interleaved_same_name_definitions_split_by_arity_and_clauses_of_one_arity_merge() {
    let code = "-module(inter).\n\nf(X)    -> X + 1;\nf(Y)    -> Y.\ng()     -> ok.\nf(X, Y) -> X + Y.\n";
    let result = extract_erlang("src/inter.erl", code);
    let fns = functions(&result, "f");
    assert_eq!(fns.len(), 2);
    let mut qualified_names: Vec<&str> = fns.iter().map(|n| n.qualified_name.as_str()).collect();
    qualified_names.sort();
    assert_eq!(qualified_names, ["inter::f/1", "inter::f/2"]);
    let f1 = qualified(&result, "inter::f/1").expect("inter::f/1");
    assert_eq!((f1.start_line, f1.end_line), (3, 4));
}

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
