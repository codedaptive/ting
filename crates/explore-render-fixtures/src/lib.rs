//! Inputs shared by file budgeting, source planning and rendering tests.
use shared_model::Node;
use tool_explore_budget::{FileBudget, RenderContext};
use tool_explore_diagnostics::{get_explore_output_budget, ExploreCandidateMeta};
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::ExploreFileGroup;

/// Empty evidence for a two-name query.
pub fn gather() -> ExploreGather {
    ExploreGather {
        query: "alpha beta".into(),
        match_query: "alpha beta".into(),
        subgraph: Default::default(),
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: Default::default(),
        set_aside_note: String::new(),
        exact_ids: Default::default(),
        named_ids: Default::default(),
        tier_ids: Default::default(),
        tier_order: Vec::new(),
        named_type_files: Default::default(),
        glue_ids: Default::default(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    }
}
/// One scored TypeScript file containing the supplied nodes.
pub fn group(nodes: Vec<Node>) -> ExploreFileGroup {
    ExploreFileGroup {
        path: "a.ts".into(),
        nodes,
        meta: ExploreCandidateMeta { score: 50.0, penalty: 1.0, ..Default::default() },
    }
}
/// Numbered, adaptive rendering with no history.
pub fn context<'a>(
    project: &'a dyn tool_protocol::ProjectHandle,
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
/// A funded section with room for two equal reservations.
pub fn budget() -> FileBudget {
    FileBudget {
        reserved: 10_000,
        allowance: 10_000,
        rule_allowance: 10_000,
        funded: 10_000,
        remaining_render: 20_000,
        source_limit: 20_000,
    }
}
