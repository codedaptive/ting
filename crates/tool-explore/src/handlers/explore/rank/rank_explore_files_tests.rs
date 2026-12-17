// codechi:test rit
use super::rank_explore_files;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::diagnostics::get_explore_output_budget;
use ::graph::graph::traversal::Subgraph;
use crate::handlers::explore::flow::ExploreFlow;
use crate::handlers::explore::gather::ExploreGather;
use crate::handlers::explore::rendering::allocate_explore_budget;
use crate::handlers::explore::rendering::ExploreAllocationCandidate;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;
use std::collections::{HashMap, HashSet};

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
fn rit_pinned_files_rank_in_pin_order_not_insertion_order() {
    let nodes = [
        func("a:alpha", "alpha", "src/a.ts"),
        func("b:beta", "beta", "src/b.ts"),
    ];
    let mut g = gather_with(&["src/b.ts", "src/a.ts"], &[], &nodes);
    let ranked = rank_explore_files(&no_index().open(), &mut g, &ExploreFlow::default(), None)
        .expect("rank");
    let order: Vec<&str> = ranked.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(order, ["src/b.ts", "src/a.ts"]);
    let ranks: Vec<usize> = ranked.files.iter().map(|f| f.meta.rank).collect();
    assert_eq!(ranks, [1, 2]);
}

#[test]
fn rit_a_pinned_file_outranks_a_higher_scoring_unpinned_file() {
    let nodes = [
        func("p:pinned_fn", "pinned_fn", "src/p.ts"),
        func("n:named_fn", "named_fn", "src/n.ts"),
    ];
    let mut g = gather_with(&["src/p.ts"], &["n:named_fn"], &nodes);
    let ranked = rank_explore_files(&no_index().open(), &mut g, &ExploreFlow::default(), None)
        .expect("rank");
    let order: Vec<&str> = ranked.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(order.first(), Some(&"src/p.ts"));
    assert!(order.contains(&"src/n.ts"));
}

/// Two named seeds, each referencing a type in a file of its own: (seed, seed file, type, type file).
const TIED: [(&str, &str, &str, &str); 2] = [
    ("fn_alpha", "src/alpha.ts", "ty_alpha", "src/alpha_shape.ts"),
    ("fn_beta", "src/beta.ts", "ty_beta", "src/beta_shape.ts"),
];

/// Both seeds belong to `tier_ids`; `tier_order` deliberately reverses that HashSet's iteration order so using
/// HashSet iteration for rescue fails regardless of its random order. Rescue follows first admission, matching the
/// pinned fork's insertion-ordered Set. Returns the project, gather, and rescued type files in seed order.
fn tied_rescue() -> (TestProject, ExploreGather, Vec<&'static str>) {
    let nodes: Vec<Node> = TIED
        .iter()
        .flat_map(|&(seed, seed_path, ty, ty_path)| {
            [
                func(seed, seed, seed_path),
                Node {
                    kind: NodeKind::Interface,
                    ..func(ty, ty, ty_path)
                },
            ]
        })
        .collect();
    let edges: Vec<Edge> = TIED
        .iter()
        .map(|&(seed, _, ty, _)| Edge {
            source: seed.into(),
            target: ty.into(),
            kind: EdgeKind::References,
            metadata: None,
            line: None,
            column: None,
            provenance: None,
        })
        .collect();
    let files: Vec<_> = TIED
        .iter()
        .flat_map(|&(_, seed_path, _, ty_path)| [seed_path, ty_path])
        .map(|path| file_record(path, Language::Typescript, 1))
        .collect();
    let project = TestProject::with_rows("rank-tied-rescue", &nodes, &edges, &files, false);

    let tiers: HashSet<String> = TIED.iter().map(|t| t.0.to_string()).collect();
    let mut seeds: Vec<String> = tiers.iter().cloned().collect();
    seeds.reverse();
    let order: Vec<(&str, &str, &str, &str)> = seeds
        .iter()
        .map(|seed| {
            *TIED
                .iter()
                .find(|t| t.0 == seed.as_str())
                .expect("a tied seed")
        })
        .collect();
    let expected: Vec<&'static str> = order.iter().map(|t| t.3).collect();
    let mut subgraph = Subgraph::default();
    for &(seed, path, _, _) in &order {
        subgraph.insert(func(seed, seed, path));
    }
    subgraph.roots = seeds.clone();
    let gather = ExploreGather {
        query: String::new(),
        match_query: seeds.join(" "),
        subgraph,
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: HashMap::new(),
        set_aside_note: String::new(),
        exact_ids: HashSet::new(),
        named_ids: seeds.iter().cloned().collect(),
        tier_ids: tiers,
        tier_order: seeds.clone(),
        named_type_files: HashSet::new(),
        glue_ids: HashSet::new(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    };
    (project, gather, expected)
}

#[test]
fn rit_tied_rescued_type_files_keep_the_seed_order_not_the_tier_set_order() {
    let (project, mut g, expected) = tied_rescue();
    let ranked =
        rank_explore_files(&project.open(), &mut g, &ExploreFlow::default(), None).expect("rank");
    let types: Vec<&str> = ranked
        .files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|path| expected.iter().any(|e| e == path))
        .collect();
    assert_eq!(types, expected);
}

#[test]
fn rit_max_files_admits_the_type_the_first_seed_names_and_cliffs_the_other() {
    let (project, mut g, expected) = tied_rescue();
    let ranked =
        rank_explore_files(&project.open(), &mut g, &ExploreFlow::default(), None).expect("rank");
    let candidates: Vec<ExploreAllocationCandidate> = ranked
        .files
        .iter()
        .map(|f| ExploreAllocationCandidate {
            path: f.path.clone(),
            score: f.meta.score,
            worth: f.meta.penalty,
            spine: false,
            pinned: false,
            named: f.meta.named,
        })
        .collect();
    let allocation = allocate_explore_budget(&candidates, get_explore_output_budget(1), 3);
    assert_eq!(allocation.cliffed, [expected[1]]);
    assert!(allocation.reserved(expected[0]).is_some());
}
