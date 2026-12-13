use std::collections::{HashMap, HashSet};
// Shared call-local fixtures for the source-planning and delivery siblings.
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::ExploreFileGroup;

use shared::{Edge, EdgeKind, Language, Node, NodeKind};

use tool_explore_diagnostics::{get_explore_output_budget, ExploreCandidateMeta};

use graph::graph::traversal::Subgraph;
use tool_support_project::IndexedProject;

use tool_explore_budget::*;
pub(crate) fn sym(name: &str, start: u32, end: u32) -> Node {
    let mut n = ::tool_support_project::test_project::node(name, NodeKind::Function, "a.ts", Language::Typescript);
    n.start_line = start;
    n.end_line = end;
    n
}
pub(crate) fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        line: Some(2),
        column: None,
        metadata: None,
        provenance: None,
    }
}
pub(crate) fn gather() -> ExploreGather {
    ExploreGather {
        query: "alpha beta".into(),
        match_query: "alpha beta".into(),
        subgraph: Subgraph::default(),
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: HashMap::new(),
        set_aside_note: String::new(),
        exact_ids: HashSet::new(),
        named_ids: HashSet::new(),
        tier_ids: HashSet::new(),
        tier_order: Vec::new(),
        named_type_files: HashSet::new(),
        glue_ids: HashSet::new(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    }
}
pub(crate) fn group(nodes: Vec<Node>) -> ExploreFileGroup {
    ExploreFileGroup {
        path: "a.ts".into(),
        nodes,
        meta: ExploreCandidateMeta { score: 50.0, penalty: 1.0, ..Default::default() },
    }
}
pub(crate) fn context<'a>(
    project: &'a IndexedProject,
    gather: &'a ExploreGather,
    flow: &'a ExploreFlow,
) -> RenderContext<'a> {
    RenderContext {
        project,
        gather,
        flow,
        budget: get_explore_output_budget(1),
        max_files: 5,
        prior: None,
        numbered: true,
        dedup: true,
        adaptive: true,
    }
}
pub(crate) fn budget() -> FileBudget {
    FileBudget {
        reserved: 10_000,
        allowance: 10_000,
        rule_allowance: 10_000,
        funded: 10_000,
        remaining_render: 20_000,
        source_limit: 20_000,
    }
}
