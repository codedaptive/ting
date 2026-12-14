//! Small call-local fixtures for controller sections and delivery proof.
use graph_traversal::Subgraph;
use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::t_node;
use tool_explore_budget::{FileSection, RenderContext, RenderLedger};
use tool_explore_dedup::file_fingerprint;
use tool_explore_diagnostics::{get_explore_output_budget, ExploreCandidateMeta};
use tool_explore_flow::ExploreFlow;
use tool_explore_gather::ExploreGather;
use tool_explore_rank::{ExploreFileGroup, RankedExplore};
use tool_explore_session::ExploreLineRange;
use explore_fixtures::ALPHA_SOURCE as SOURCE;

fn alpha() -> Node {
    Node { file_path: "src/a.ts".into(), end_line: 2, ..t_node("alphaFlow", NodeKind::Function) }
}

pub fn project() -> project_fake::FakeProject {
    let node = alpha();
    let tree = explore_fixtures::indexed_source(&node, SOURCE);
    let mut project = project_fake::FakeProject::with_rows(&tree.dir.path, &tree.rows()).unwrap();
    project.sources.insert(tree.path, tree.text, tree.record.modified_at);
    project.on_close(move || drop(tree.dir))
}

pub fn gather() -> ExploreGather {
    let mut subgraph = Subgraph::default();
    subgraph.insert(alpha());
    subgraph.roots.push("alphaFlow".into());
    ExploreGather {
        query: "alphaFlow".into(),
        match_query: "alphaFlow".into(),
        subgraph,
        ..explore_render_fixtures::gather()
    }
}
pub fn file() -> ExploreFileGroup {
    ExploreFileGroup {
        path: "src/a.ts".into(),
        nodes: vec![alpha()],
        meta: ExploreCandidateMeta { score: 50.0, penalty: 1.0, ..Default::default() },
    }
}
pub fn ranked() -> RankedExplore {
    RankedExplore {
        files: vec![file()],
        peripheral: Vec::new(),
        grouped: 1,
        past_low_value: 1,
        past_floor: 1,
        score_floor: 10.0,
        max_graph: 1.0,
        gate_applied: false,
    }
}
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
        max_files: 4,
        prior: None,
        numbered: true,
        dedup: false,
        adaptive: true,
    }
}
pub fn section() -> FileSection {
    FileSection {
        path: "src/a.ts".into(),
        header: "**`src/a.ts`** — alphaFlow(function)".into(),
        language: "typescript".into(),
        body: format!("1\t{}", SOURCE.trim_end()),
        pointer: String::new(),
        ranges: vec![ExploreLineRange { start: 1, end: 1 }],
        covered: Vec::new(),
        fingerprint: file_fingerprint(SOURCE),
        wanted: Vec::new(),
        clipped: false,
        mode: "whole".into(),
        full_body: String::new(),
        full_ranges: Vec::new(),
        full_proof_ranges: Vec::new(),
        delivered_ranges: vec![ExploreLineRange { start: 1, end: 1 }],
        dedup_saved_chars: 0,
    }
}
pub fn ledger(sections: Vec<FileSection>) -> RenderLedger {
    RenderLedger {
        total_chars: 100,
        files_included: sections.len(),
        sections,
        source_spent: 0,
        new_source_chars: 0,
        reserved_so_far: 0,
        unsettled_soft: 0,
        reserved_total: 0,
        render_ceiling: 19_000,
    }
}
