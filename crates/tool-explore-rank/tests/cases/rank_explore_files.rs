use shared::{Edge, EdgeKind, Language, Node, NodeKind};
use tool_explore_rank::rank_explore_files;

use graph::graph::traversal::Subgraph;
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;

use std::collections::{HashMap, HashSet};
use tool_support_project::test_project::{file_record, TestProject};

fn func(id: &str, name: &str, path: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: path.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 3,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn gather_with(pinned: &[&str], named: &[&str], nodes: &[Node]) -> ExploreGather {
    let mut subgraph = Subgraph::default();
    for node in nodes {
        subgraph.insert(node.clone());
    }
    ExploreGather {
        query: String::new(),
        match_query: "alpha beta".into(),
        subgraph,
        pinned: pinned.iter().map(|p| p.to_string()).collect(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: HashMap::new(),
        set_aside_note: String::new(),
        exact_ids: HashSet::new(),
        named_ids: named.iter().map(|id| id.to_string()).collect(),
        tier_ids: HashSet::new(),
        tier_order: Vec::new(),
        named_type_files: HashSet::new(),
        glue_ids: HashSet::new(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    }
}

fn no_index() -> TestProject {
    TestProject::with_rows("rank-empty", &[], &[], &[], false)
}

#[test]
fn pinned_files_rank_in_pin_order_not_insertion_order() {
    let nodes = [func("a:alpha", "alpha", "src/a.ts"), func("b:beta", "beta", "src/b.ts")];
    let mut g = gather_with(&["src/b.ts", "src/a.ts"], &[], &nodes);
    let ranked = rank_explore_files(&no_index().open(), &mut g, &ExploreFlow::default(), None).expect("rank");
    let order: Vec<&str> = ranked.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(order, ["src/b.ts", "src/a.ts"]);
    let ranks: Vec<usize> = ranked.files.iter().map(|f| f.meta.rank).collect();
    assert_eq!(ranks, [1, 2]);
}

#[test]
fn a_pinned_file_outranks_a_higher_scoring_unpinned_file() {
    let nodes = [func("p:pinned_fn", "pinned_fn", "src/p.ts"), func("n:named_fn", "named_fn", "src/n.ts")];
    let mut g = gather_with(&["src/p.ts"], &["n:named_fn"], &nodes);
    let ranked = rank_explore_files(&no_index().open(), &mut g, &ExploreFlow::default(), None).expect("rank");
    let order: Vec<&str> = ranked.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(order.first(), Some(&"src/p.ts"));
    assert!(order.contains(&"src/n.ts"));
}

#[path = "rank_explore_files_rescue.rs"]
mod rescue;
