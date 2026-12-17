// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::{context, gather, group};
use super::plan_explore_edge_ranges::{plan_edge_ranges_over, plan_explore_edge_ranges};
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::source::SourceView;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

fn func(id: &str) -> Node {
    node(id, NodeKind::Function, "a.ts", Language::Typescript)
}

fn edge(target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: "n".into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: None,
        provenance: None,
    }
}

#[test]
fn rit_edge_sites_are_deduped_by_line_and_target_and_skip_containment_and_lines_outside_the_file() {
    let edges = [
        edge("t1", EdgeKind::Calls, Some(2)),
        edge("t1", EdgeKind::Calls, Some(2)),
        edge("t2", EdgeKind::Contains, Some(1)),
        edge("t3", EdgeKind::Calls, Some(0)),
        edge("t4", EdgeKind::Calls, Some(9)),
        edge("t5", EdgeKind::Calls, Some(1)),
    ];
    let mut nodes = vec![func("n")];
    nodes.extend(["t1", "t2", "t3", "t4", "t5"].map(func));
    let fixture = TestProject::with_rows("edge-sites", &nodes, &edges, &[], false);
    let project = fixture.open();
    let mut g = gather();
    g.subgraph.insert(func("t1"));
    g.subgraph.insert(func("t5"));
    let flow = ExploreFlow::default();
    let text = "line\n".repeat(5);
    let ranges = plan_explore_edge_ranges(
        &context(&project, &g, &flow),
        &group(vec![func("n")]),
        &SourceView::new(&text, true),
    );
    let mut sites: Vec<(u32, u32, String)> = ranges
        .iter()
        .map(|r| (r.start, r.end, r.name.clone()))
        .collect();
    sites.sort();
    assert_eq!(sites, [(1, 1, "t5".to_string()), (2, 2, "t1".to_string())]);
    assert!(ranges
        .iter()
        .all(|r| r.importance == 2.0 && !r.definition && !r.spine));
}

fn class_edge_sites(language: Language) -> Vec<(u32, u32, String, String)> {
    let source = node("n", NodeKind::Class, "source", language);
    let mut g = gather();
    g.subgraph.insert(node("member", NodeKind::Struct, "target", language));
    g.subgraph.insert(node("callee", NodeKind::Function, "target", language));
    let edges = vec![
        edge("member", EdgeKind::References, Some(2)),
        edge("callee", EdgeKind::Calls, Some(3)),
    ];
    plan_edge_ranges_over(&[source], &g.subgraph, 4, |_| edges.clone())
        .into_iter()
        .map(|r| (r.start, r.end, r.name, r.kind))
        .collect()
}

#[test]
fn zut_cfamily_edge_ranges_objc_class_skips_member_reference_but_keeps_call() {
    assert_eq!(
        class_edge_sites(Language::Objc),
        [(3, 3, "callee".into(), "calls".into())]
    );
}

#[test]
fn zut_cfamily_edge_ranges_typescript_class_keeps_reference_and_call() {
    assert_eq!(
        class_edge_sites(Language::Typescript),
        [
            (2, 2, "member".into(), "references".into()),
            (3, 3, "callee".into(), "calls".into()),
        ]
    );
}
