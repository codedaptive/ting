// codechi:test rit
use super::build_adaptive_source::build_adaptive_source;
use super::{AdaptiveSource, FileBudget, RenderContext};
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use crate::explore::diagnostics::ExploreOutputBudget;
use crate::explore::session::ExploreLineRange;
use crate::explore::source::prove_emitted_ranges;
use crate::explore::source::SourceView;
use ::graph::graph::traversal::Subgraph;
use crate::handlers::explore::flow::ExploreFlow;
use crate::handlers::explore::flow::FlowStep;
use crate::handlers::explore::gather::ExploreGather;
use crate::handlers::explore::rank::ExploreFileGroup;
use ::tool_support::project::test_project::TestProject;
use std::collections::{HashMap, HashSet};

const CHILD: &str = "src/child.ts";

// Line 3 names `run` at offset 0; `stop` is named on line 8, one line past its start (line 7).
// `ghost` (11-14) is blank, so its signature is skipped. `dispose` (15-18) is named nowhere near
// its start, so it falls back to line 15.
const CHILD_TEXT: &str = "export class Child extends Base {\n\n  run(): void {\n    this.x = 1;\n  }\n\n  // notes\n  stop(): void {\n  }\n\n  \n  \n  \n  \n  fallback(): void {\n  }\n\n\n}";

fn sym(id: &str, name: &str, kind: NodeKind, path: &str, start: u32, end: u32) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: name.into(),
        file_path: path.into(),
        language: Language::Typescript,
        start_line: start,
        end_line: end,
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

fn child_nodes() -> Vec<Node> {
    vec![
        sym("child:Child", "Child", NodeKind::Class, CHILD, 1, 19),
        sym("child:run", "run", NodeKind::Method, CHILD, 3, 5),
        sym("child:stop", "stop", NodeKind::Method, CHILD, 7, 9),
        sym("child:ghost", "ghost", NodeKind::Method, CHILD, 11, 14),
        sym("child:dispose", "dispose", NodeKind::Method, CHILD, 15, 18),
    ]
}

fn extends(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Extends,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

fn chain_node() -> Node {
    sym("a:A", "A", NodeKind::Class, "src/others.ts", 1, 2)
}

/// Child extends Base, and three more classes extend Base too: Child is a sibling of a polymorphic family.
fn family_store(label: &str) -> TestProject {
    let mut rows = child_nodes();
    rows.push(sym(
        "base:Base",
        "Base",
        NodeKind::Class,
        "src/base.ts",
        1,
        2,
    ));
    rows.push(sym("a:A", "A", NodeKind::Class, "src/others.ts", 1, 2));
    rows.push(sym("b:B", "B", NodeKind::Class, "src/others.ts", 3, 4));
    rows.push(sym("c:C", "C", NodeKind::Class, "src/others.ts", 5, 6));
    let edges = [
        extends("child:Child", "base:Base"),
        extends("a:A", "base:Base"),
        extends("b:B", "base:Base"),
        extends("c:C", "base:Base"),
    ];
    TestProject::with_rows(label, &rows, &edges, &[], false)
}

fn empty_gather() -> ExploreGather {
    ExploreGather {
        query: String::new(),
        match_query: String::new(),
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

fn output_budget() -> ExploreOutputBudget {
    ExploreOutputBudget {
        max_output_chars: 60_000,
        default_max_files: 5,
        max_chars_per_file: 10_000,
        gap_threshold: 0,
        max_symbols_in_file_header: 0,
        max_edges_per_relationship_kind: 0,
        include_relationships: false,
        include_additional_files: false,
        include_completeness_signal: false,
        include_budget_note: false,
    }
}

fn file_budget() -> FileBudget {
    FileBudget {
        reserved: 10_000,
        allowance: 10_000,
        rule_allowance: 10_000,
        funded: 10_000,
        remaining_render: 10_000,
        source_limit: 100_000,
    }
}

/// Run the real adaptive path over one file group, with `chain` as the flow spine.
fn adaptive_source(
    store: &TestProject,
    group: Vec<Node>,
    text: &str,
    chain: Vec<Node>,
    numbered: bool,
    adaptive: bool,
) -> Option<AdaptiveSource> {
    let project = store.open();
    let gather = empty_gather();
    let flow = ExploreFlow {
        chain: chain
            .into_iter()
            .map(|node| FlowStep { node, edge: None })
            .collect(),
        ..Default::default()
    };
    let budget = file_budget();
    let ctx = RenderContext {
        project: &project,
        top: ::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), store.root()),
        gather: &gather,
        flow: &flow,
        budget: output_budget(),
        max_files: 5,
        prior: None,
        numbered,
        dedup: false,
        adaptive,
    };
    let group = ExploreFileGroup {
        path: CHILD.into(),
        nodes: group,
        meta: ExploreCandidateMeta::default(),
    };
    build_adaptive_source(
        &ctx,
        &group,
        &SourceView::new(text, numbered),
        &SourceView::new(text, false),
        &budget,
    )
}

fn texts(out: &AdaptiveSource) -> Vec<&str> {
    out.parts.iter().map(|p| p.text.as_str()).collect()
}

#[test]
fn rit_each_signature_is_the_name_bearing_line_within_four_lines_numbered_and_trimmed() {
    let store = family_store("adaptive-numbered");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        true,
    )
    .expect("a sibling file off the spine takes the adaptive path");
    assert_eq!(
        texts(&out),
        [
            "1\texport class Child extends Base {",
            "3\trun(): void {",
            "8\tstop(): void {",
            "15\tfallback(): void {",
        ]
    );
}

#[test]
fn rit_unnumbered_signatures_are_trimmed_with_no_line_number() {
    let store = family_store("adaptive-unnumbered");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        false,
        true,
    )
    .expect("a sibling file off the spine takes the adaptive path");
    assert_eq!(
        texts(&out),
        [
            "export class Child extends Base {",
            "run(): void {",
            "stop(): void {",
            "fallback(): void {",
        ]
    );
}

#[test]
fn rit_a_symbol_whose_name_is_absent_from_four_lines_is_signed_by_its_start_line() {
    let store = family_store("adaptive-fallback");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        true,
    )
    .expect("a sibling file off the spine takes the adaptive path");
    assert!(out
        .parts
        .iter()
        .any(|p| p.range == ExploreLineRange { start: 15, end: 15 }
            && p.text == "15\tfallback(): void {"));
}

#[test]
fn rit_a_blank_signature_is_not_emitted() {
    let store = family_store("adaptive-blank");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        true,
    )
    .expect("a sibling file off the spine takes the adaptive path");
    assert!(!out.parts.iter().any(|p| (11..=14).contains(&p.range.start)));
}

#[test]
fn rit_signatures_past_the_cap_are_dropped_and_counted() {
    let mut text = vec!["export class Child extends Base {".to_string()];
    let mut nodes = vec![sym("child:Child", "Child", NodeKind::Class, CHILD, 1, 14)];
    for i in 0..13u32 {
        text.push(format!("  m{i}(): void {{"));
        nodes.push(sym(
            &format!("child:m{i}"),
            &format!("m{i}"),
            NodeKind::Method,
            CHILD,
            i + 2,
            i + 2,
        ));
    }
    let text = text.join("\n");
    let store = family_store("adaptive-cap");
    let out = adaptive_source(&store, nodes, &text, vec![chain_node()], true, true)
        .expect("a sibling file off the spine takes the adaptive path");
    assert_eq!(out.parts.len(), 12);
    assert_eq!(out.dropped, 2);
    assert_eq!(texts(&out).last().copied(), Some("12\tm10(): void {"));
}

#[test]
fn rit_only_the_verbatim_unindented_signature_proves_its_span() {
    let store = family_store("adaptive-proof");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        true,
    )
    .expect("a sibling file off the spine takes the adaptive path");
    assert_eq!(
        prove_emitted_ranges(&SourceView::new(CHILD_TEXT, true), &out.parts),
        [ExploreLineRange { start: 1, end: 1 }]
    );
}

#[test]
fn with_adaptive_off_the_file_takes_no_adaptive_path() {
    let store = family_store("adaptive-off");
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        false,
    );
    assert!(out.is_none());
}

#[test]
fn rit_a_file_holding_the_flow_spine_is_not_adaptive() {
    let store = family_store("adaptive-spine");
    let run = child_nodes().remove(1);
    let out = adaptive_source(&store, child_nodes(), CHILD_TEXT, vec![run], true, true);
    assert!(out.is_none());
}

#[test]
fn rit_a_file_without_a_sibling_relation_is_not_adaptive() {
    let store = TestProject::with_rows("adaptive-no-sibling", &child_nodes(), &[], &[], false);
    let out = adaptive_source(
        &store,
        child_nodes(),
        CHILD_TEXT,
        vec![chain_node()],
        true,
        true,
    );
    assert!(out.is_none());
}
