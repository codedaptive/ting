// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:1484-1553; prerequisite persisted at :5545-5563.
use super::go_method_contains_edges;
use crate::synthesis::staged_synthesis_graph_tests::{edge, go_edge, go_graph, Graph};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

fn run(graph: &Graph) -> Vec<::shared::Edge> { go_method_contains_edges(graph, &MemoryContext::default()) }

#[test]
fn zut_cross_file_type_alias_emits_exact_edge() {
    assert_eq!(run(&go_graph()), vec![go_edge()]);
}
#[test]
fn zut_same_file_type_alias_emits_edge() {
    // Kernel go.rs:535-543 does not attach aliases.
    let mut graph = go_graph(); graph.nodes[1].file_path = "pkg/types.go".into();
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_existing_type_parent_suppresses_edge() {
    let mut graph = go_graph();
    graph.nodes.push(node("parent", NodeKind::Struct, "S", "S", "pkg/method.go", Language::Go, 1));
    graph.edges.push(edge("parent", "method", EdgeKind::Contains, None, None));
    assert!(run(&graph).is_empty());
}
#[test]
fn zut_file_and_function_parents_do_not_suppress_edge() {
    let mut graph = go_graph();
    graph.nodes.push(node("file", NodeKind::File, "file", "file", "pkg/method.go", Language::Go, 1));
    graph.nodes.push(node("fn", NodeKind::Function, "fn", "fn", "pkg/method.go", Language::Go, 2));
    graph.edges.extend([edge("file", "method", EdgeKind::Contains, None, None), edge("fn", "method", EdgeKind::Contains, None, None)]);
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_different_directory_owner_is_skipped() {
    let mut graph = go_graph(); graph.nodes[0].file_path = "other/types.go".into();
    assert!(run(&graph).is_empty());
}
#[test]
fn zut_non_go_owner_is_skipped() {
    let mut graph = go_graph(); graph.nodes[0].language = Language::Java;
    assert!(run(&graph).is_empty());
}
#[test]
fn zut_first_same_directory_owner_wins() {
    // Fork pin: callback-synthesizer.ts:1536-1544 (4fdda779) takes the first same-directory owner in getNodesByName's file-path order (then line, id; queries.ts:1828-1832), so build-tag and _test variants keep that pick. Correct answer: zut_owner_in_the_methods_build_variant_wins.
    let mut graph = go_graph();
    graph.nodes.push(node("later", NodeKind::Struct, "B", "B", "pkg/types_test.go", Language::Go, 1));
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
#[ignore = "fork wrong: callback-synthesizer.ts:1536-1544; correct answer"]
fn zut_owner_in_the_methods_build_variant_wins() {
    let mut graph = go_graph();
    graph.nodes[0].file_path = "pkg/conn_linux.go".into();
    graph.nodes[1].file_path = "pkg/dial_windows.go".into();
    graph.nodes.push(node("windows", NodeKind::TypeAlias, "B", "B", "pkg/conn_windows.go", Language::Go, 3));
    assert_eq!(run(&graph), vec![::shared::Edge { source: "windows".into(), ..go_edge() }]);
}
#[test]
fn zut_receiver_uses_last_separator() {
    let mut graph = go_graph(); graph.nodes[1].qualified_name = "a::B::m".into();
    assert!(run(&graph).is_empty());
    graph.nodes[0].name = "a::B".into();
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_missing_or_empty_receiver_is_skipped() {
    let mut graph = go_graph();
    for qualified in ["m", "", "::m"] {
        graph.nodes[1].qualified_name = qualified.into();
        assert!(run(&graph).is_empty(), "{qualified}");
    }
}
#[test]
fn zut_backslash_separator_keeps_equal_prefix_without_separators() {
    let mut graph = go_graph(); graph.nodes[0].file_path = "pkg\\types.go".into();
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_mixed_separator_prefixes_do_not_match_fork_pin() {
    // Fork pin: callback-synthesizer.ts:1511-1514 (4fdda779) dirOf slices the original path, not the slash-normalised one. Correct answer: zut_mixed_separator_paths_to_one_directory_match.
    let mut graph = go_graph();
    graph.nodes[0].file_path = "a\\pkg\\types.go".into();
    graph.nodes[1].file_path = "a/pkg/chain.go".into();
    assert!(run(&graph).is_empty());
}
#[test]
#[ignore = "fork wrong: callback-synthesizer.ts:1511-1514; correct answer"]
fn zut_mixed_separator_paths_to_one_directory_match() {
    let mut graph = go_graph();
    graph.nodes[0].file_path = "a\\pkg\\types.go".into();
    graph.nodes[1].file_path = "a/pkg/chain.go".into();
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_non_go_method_is_skipped() {
    let mut graph = go_graph(); graph.nodes[1].language = Language::Java;
    assert!(run(&graph).is_empty());
}
#[test]
fn zut_duplicate_method_does_not_duplicate_edge() {
    let mut graph = go_graph(); graph.nodes.push(graph.nodes[1].clone());
    assert_eq!(run(&graph), vec![go_edge()]);
}
#[test]
fn zut_each_supported_type_kind_can_own_a_method() {
    for kind in [NodeKind::Struct, NodeKind::Class, NodeKind::Interface, NodeKind::Enum, NodeKind::TypeAlias] {
        let mut graph = go_graph(); graph.nodes[0].kind = kind;
        assert_eq!(run(&graph), vec![go_edge()], "{kind:?}");
    }
}

