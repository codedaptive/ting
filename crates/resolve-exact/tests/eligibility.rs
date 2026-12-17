//! Exact-name matching: eligibility filters, the single-candidate confidences, ranking and the ceiling.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_exact::match_by_exact_name;
use resolve_go_memo::GoMemo;
use resolve_name_memo::ExactNameMemo;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn func(id: &str, name: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        name,
        &format!("{file}::{name}"),
        file,
        language,
        line,
    )
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    match_by_exact_name(r, &context_of(nodes), &[], &ExactNameMemo::default(), &GoMemo::default()).map(|m| {
        assert_eq!(m.resolved_by, ResolvedBy::ExactMatch);
        (m.target_node_id, m.confidence)
    })
}

fn lexical_reach_nodes(file: &str, language: Language) -> Vec<Node> {
    let mut outer = node("outer", NodeKind::Function, "outer", "outer", file, language, 1);
    outer.end_line = 10;
    let mut nested = node(
        "nested", NodeKind::Function, "join", "outer::join", file, language, 2,
    );
    nested.end_line = 4;
    vec![outer, nested]
}

#[test]
fn lexical_reach_prefers_reachable_namesake_over_same_file_nested_function() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.py", Language::Python, 20);
    let mut nodes = lexical_reach_nodes("a.py", Language::Python);
    nodes.push(func("top", "join", "b.py", Language::Python, 1));
    assert_eq!(target(&r, nodes).map(|(id, _)| id), Some("top".into()));
}

#[test]
fn lexical_reach_keeps_nested_function_inside_outer() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.swift", Language::Swift, 5);
    assert_eq!(
        target(&r, lexical_reach_nodes("a.swift", Language::Swift)).map(|(id, _)| id),
        Some("nested".into())
    );
}

#[test]
fn lexical_reach_keeps_c_nested_function_from_outside() {
    // fork name-matcher.ts:14655-14656 and :1733 isLexicallyReachable.
    let r = uref("caller", "join", EdgeKind::Calls.into(), "a.c", Language::C, 20);
    assert_eq!(
        target(&r, lexical_reach_nodes("a.c", Language::C)).map(|(id, _)| id),
        Some("nested".into())
    );
}

#[test]
fn exact_name_family_objc_reference_to_c_header_declaration_gets_point_nine() {
    let r = uref(
        "struct:Holder", "tokenizer", EdgeKind::References.into(), "src/Holder.m", Language::Objc, 28,
    );
    let declaration = node(
        "c-type", NodeKind::TypeAlias, "tokenizer", "tokenizer", "include/tokenizer.h", Language::C, 48,
    );
    assert_eq!(target(&r, vec![declaration]), Some(("c-type".into(), 0.9)));
}

#[test]
fn a_lone_cross_language_candidate_gets_half() {
    let got = target(
        &call("go", "a.ts", Language::Typescript),
        vec![func("f", "go", "x.py", Language::Python, 1)],
    );
    assert_eq!(got, Some(("f".into(), 0.5)));
}
