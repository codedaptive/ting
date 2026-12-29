//! Small call-local fixtures for controller sections and delivery proof.
use super::{
    flow::ExploreFlow,
    gather::ExploreGather,
    rank::{ExploreFileGroup, RankedExplore},
    rendering::{FileSection, RenderContext, RenderLedger},
};
use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use ::shared::Language;
use ::source_files::hash_content;
use ::shared::NodeKind;
use crate::explore::dedup::file_fingerprint;
use crate::explore::diagnostics::get_explore_output_budget;
use crate::explore::diagnostics::ExploreCandidateMeta;
use crate::explore::session::ExploreLineRange;
use ::graph::graph::traversal::Subgraph;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
/// `src/a.ts` on disk. Its record carries this text's size and rule 33 hash, so the file is current, not stale.
pub const SOURCE: &str = "export function alphaFlow() { return 1; }\n";
pub fn project() -> TestProject {
    let p = TestProject::with_rows(
        "explore-controller",
        &[node(
            "alphaFlow",
            NodeKind::Function,
            "src/a.ts",
            Language::Typescript,
        )],
        &[],
        &[FileRecord {
            content_hash: hash_content(SOURCE),
            size: SOURCE.len() as u64,
            ..file_record("src/a.ts", Language::Typescript, 1)
        }],
        true,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a.ts"), SOURCE).unwrap();
    p
}
pub fn gather() -> ExploreGather {
    let mut subgraph = Subgraph::default();
    subgraph.insert(node(
        "alphaFlow",
        NodeKind::Function,
        "src/a.ts",
        Language::Typescript,
    ));
    subgraph.roots.push("alphaFlow".into());
    ExploreGather {
        query: "alphaFlow".into(),
        match_query: "alphaFlow".into(),
        subgraph,
        pinned: Vec::new(),
        unresolved_paths: Vec::new(),
        outside_paths: Vec::new(),
        anchors: Vec::new(),
        anchor_spans: Default::default(),
        set_aside_note: String::new(),
        exact_ids: Default::default(),
        named_ids: Default::default(),
        tier_ids: Default::default(),
        tier_order: Default::default(),
        named_type_files: Default::default(),
        glue_ids: Default::default(),
        unresolved_names: Vec::new(),
        focus_dropped: false,
        low_confidence: false,
    }
}
pub fn file() -> ExploreFileGroup {
    ExploreFileGroup {
        path: "src/a.ts".into(),
        nodes: vec![node(
            "alphaFlow",
            NodeKind::Function,
            "src/a.ts",
            Language::Typescript,
        )],
        meta: ExploreCandidateMeta {
            score: 50.0,
            penalty: 1.0,
            ..Default::default()
        },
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
    project: &'a ::tool_support::project::IndexedProject,
    gather: &'a ExploreGather,
    flow: &'a ExploreFlow,
) -> RenderContext<'a> {
    RenderContext {
        project,
        top: ::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), project.root()),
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
