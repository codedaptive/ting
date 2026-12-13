use std::collections::{HashMap, HashSet};
// Shared call-local fixtures for the source-planning and delivery siblings.
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::ExploreFileGroup;

use ::shared::Node;

use tool_explore_diagnostics::{get_explore_output_budget, ExploreCandidateMeta};

use graph::graph::traversal::Subgraph;
use tool_support_project::IndexedProject;

use tool_explore_budget::*;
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
pub(crate) fn ledger(sections: Vec<FileSection>, ceiling: usize) -> RenderLedger {
    let total_chars = 0;
    RenderLedger {
        sections,
        total_chars,
        files_included: 0,
        source_spent: 0,
        new_source_chars: 0,
        reserved_so_far: 0,
        unsettled_soft: 0,
        reserved_total: 0,
        render_ceiling: ceiling,
    }
}
