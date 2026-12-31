//! Shared call-local fixtures for the source-planning and delivery siblings.
use super::super::{flow::ExploreFlow, gather::ExploreGather, rank::ExploreFileGroup};
use super::*;
use ::server_core::projects::ProjectHandle;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::dedup::file_fingerprint;
use crate::explore::diagnostics::get_explore_output_budget;
use crate::explore::diagnostics::ExploreCandidateMeta;
use crate::explore::session::ExploreCallRecord;
use crate::explore::session::ExploreEmission;
use crate::explore::session::ExploreFileEmission;
use crate::explore::session::ExploreLineRange;
use crate::explore::session::ExploreProjectState;
use crate::explore::source::SourceView;
use ::graph::graph::traversal::Subgraph;
use ::tool_support::project::IndexedProject;
use std::collections::{HashMap, HashSet};
pub(crate) fn sym(name: &str, start: u32, end: u32) -> Node {
    let mut n = ::tool_support::project::test_project::node(
        name,
        NodeKind::Function,
        "a.ts",
        Language::Typescript,
    );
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
        meta: ExploreCandidateMeta {
            score: 50.0,
            penalty: 1.0,
            ..Default::default()
        },
    }
}
pub(crate) fn context<'a>(
    project: &'a IndexedProject,
    gather: &'a ExploreGather,
    flow: &'a ExploreFlow,
) -> RenderContext<'a> {
    RenderContext {
        project,
        top: ::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), project.root()),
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
pub(crate) fn range(start: u32, end: u32, importance: f64) -> ExploreRange {
    ExploreRange {
        start,
        end,
        importance,
        name: format!("n{start}"),
        kind: "function".into(),
        spine: false,
        spine_call_line: None,
        qualified_name: None,
        named: importance >= 9.0,
        definition: true,
    }
}
pub(crate) fn plan<'a>(text: &'a str, ranges: Vec<ExploreRange>) -> ClusterPlan<'a> {
    let clusters = cluster_ranges(&ranges, 0);
    ClusterPlan {
        path: "a.ts".into(),
        view: SourceView::new(text, true),
        raw_view: SourceView::new(text, false),
        ranges,
        clusters,
        oversize: Vec::new(),
        gap: 0,
        served: Vec::new(),
        pinned: false,
        exact_focus: Vec::new(),
    }
}
pub(crate) fn section() -> FileSection {
    FileSection {
        path: "a.ts".into(),
        header: "**a.ts**".into(),
        language: "typescript".into(),
        body: String::new(),
        pointer: "already served".into(),
        ranges: Vec::new(),
        covered: vec![ExploreLineRange { start: 1, end: 2 }],
        fingerprint: "hash".into(),
        wanted: Vec::new(),
        clipped: false,
        mode: "whole".into(),
        full_body: "1\talpha\n2\t  beta".into(),
        full_ranges: vec![ExploreLineRange { start: 1, end: 2 }],
        full_proof_ranges: vec![ExploreLineRange { start: 1, end: 2 }],
        delivered_ranges: Vec::new(),
        dedup_saved_chars: 12,
    }
}
pub(crate) fn ledger(sections: Vec<FileSection>, ceiling: usize) -> RenderLedger {
    let total_chars = sections
        .iter()
        .map(|s| ::search::search::js_length(&section_text(s)))
        .sum();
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
pub(crate) fn prior(
    text: &str,
    fingerprint: Option<String>,
    ranges: Vec<ExploreLineRange>,
) -> ExploreProjectState {
    ExploreProjectState {
        project_root: String::new(),
        call_count: 1,
        response_bytes: 0,
        calls: vec![ExploreCallRecord {
            index: 1,
            emission: ExploreEmission {
                project_root: String::new(),
                query: "alpha".into(),
                files: vec![ExploreFileEmission {
                    path: "a.ts".into(),
                    ranges,
                    bytes: u64::try_from(text.len()).unwrap(),
                    fingerprint,
                    ranges_truncated: false,
                }],
                source_bytes: 0,
                response_bytes: 0,
            },
        }],
    }
}
pub(crate) fn matching_prior(text: &str, end: u32) -> ExploreProjectState {
    prior(
        text,
        Some(file_fingerprint(text)),
        vec![ExploreLineRange { start: 1, end }],
    )
}
