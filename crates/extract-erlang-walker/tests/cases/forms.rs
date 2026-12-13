use crate::*;

#[test]
fn application_resources_ignore_irrelevant_properties_and_nonatom_dependencies() {
    let result = extract_tree_sitter("src/m.APP.SRC", "{application, m, [{description, \"nothing\"}, {env, [{x, ignored}]}, {mod, {boot, []}}, {applications, [kernel, \"skip\"]}] }.", &ErlangExtractor::default());
    let refs: Vec<_> = result.unresolved_references.iter().map(|r| (r.reference_name.as_str(), r.reference_kind)).collect();
    assert_eq!(
        refs,
        [("boot", ReferenceKind::Edge(EdgeKind::References)), ("kernel", ReferenceKind::Edge(EdgeKind::Imports))]
    );
}

#[test]
fn behaviour_reference_is_attributed_to_the_namespace_and_positioned_on_the_attribute() {
    let result = run("-module(m).\n-behaviour('contract').\nf() -> ok.");
    let reference =
        result.unresolved_references.iter().find(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements)).unwrap();
    assert_eq!(reference.from_node_id, named(&result, "m").id);
    assert_eq!((&*reference.reference_name, reference.line, reference.column), ("contract", 2, 0));
}

#[test]
fn continuation_extends_end_line_but_keeps_the_first_end_column() {
    let result = run("-module(m).\nf(X) -> ok;\nf(X) -> longer_atom.\n");
    let function = named(&result, "f");
    assert_eq!((function.start_line, function.end_line, function.end_column), (2, 3, 11));
    assert_eq!(result.nodes.iter().filter(|n| n.name == "f").count(), 1);
}

#[test]
fn a_function_after_non_ascii_text_keeps_the_comment_above_it_as_docstring() {
    let result = run("-module(m).\n%% Größe: 3 × 4.\nf(X) -> X.\n");
    assert_eq!(named(&result, "f").docstring.as_deref(), Some("Größe: 3 × 4."));
}

#[test]
fn comments_do_not_detach_a_matching_spec_or_move_its_docstring_to_the_clause() {
    let result = run("-module(m).\n%% docs\n-spec f(atom()) -> ok.\n% clause note\nf(X) -> ok.\n");
    let f = named(&result, "f");
    assert_eq!(f.signature.as_deref(), Some("-spec f(atom()) -> ok."));
    assert_eq!(f.docstring.as_deref(), Some("docs"));
}

#[test]
fn record_types_and_default_values_are_consumed_and_fields_keep_optional_flags_unset() {
    let result = run("-module(m). -record(r, {x = build() :: term()}).");
    let field = named(&result, "x");
    assert_eq!(field.qualified_name, "m::r::x");
    assert!(field.signature.is_none() && field.is_static.is_none() && field.is_exported.is_none());
    assert!(references(&result, EdgeKind::Calls).is_empty());
}

#[test]
fn a_record_after_non_ascii_text_keeps_the_comment_above_it_as_docstring() {
    let result = run("-module(m).\n%% Grüße für r.\n-record(r, {x}).\n");
    assert_eq!(named(&result, "r").docstring.as_deref(), Some("Grüße für r."));
}

#[test]
fn type_alias_and_opaque_have_signatures_but_no_executable_body_references() {
    let result = run("-module(m). -type key() :: atom(). -opaque handle() :: reference().");
    assert_eq!(named(&result, "key").signature.as_deref(), Some("-type key() :: atom()."));
    assert_eq!(named(&result, "handle").signature.as_deref(), Some("-opaque handle() :: reference()."));
    assert!(references(&result, EdgeKind::Calls).is_empty());
}

#[test]
fn replacement_call_and_use_site_have_different_owners() {
    let result = run("-module(m). -define(M(X), other:go(X)). f() -> ?M(1).");
    let macro_id = &named(&result, "M").id;
    let function_id = &named(&result, "f").id;
    let refs: Vec<_> = result.unresolved_references.iter().map(|r| (&r.from_node_id, r.reference_name.as_str())).collect();
    assert_eq!(refs, [(macro_id, "other::go/1"), (function_id, "M")]);
}

#[test]
fn include_paths_and_import_modules_each_create_one_node_and_one_reference() {
    let result = run("-module(m).\n-include(\"r.hrl\").\n-include_lib(\"kernel/r.hrl\").\n-import('lists', [map/2]).");
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, ["r.hrl", "kernel/r.hrl", "lists"]);
    assert_eq!(references(&result, EdgeKind::Imports), imports);
    assert_eq!(named(&result, "r.hrl").signature.as_deref(), Some("-include(\"r.hrl\")."));
}

#[test]
fn reusing_an_adapter_for_the_same_path_never_reuses_exports_or_clause_merge_or_server_macros() {
    let extractor = ErlangExtractor::default();
    let first = extract_tree_sitter(
        "src/m.erl",
        "-module(m). -export([f/0]). -define(S, other). f() -> gen_server:call(?S, go).",
        &extractor,
    );
    assert_eq!(named(&first, "f").is_exported, Some(true));
    let second = extract_tree_sitter("src/m.erl", "-module(m). f() -> gen_server:call(?S, go).", &extractor);
    assert_eq!(named(&second, "f").is_exported, Some(false));
    assert!(!references(&second, EdgeKind::Calls).contains(&"other::handle_call/3"));
}

#[test]
fn exports_and_clause_merging_distinguish_arities() {
    let result = run("-module(m). -export([f/1]). f() -> ok. f(X) -> X.");
    for (qualified, exported) in [("m::f/0", false), ("m::f/1", true)] {
        let f = result.nodes.iter().find(|n| n.qualified_name == qualified).unwrap();
        assert_eq!(f.is_exported, Some(exported));
    }
}
