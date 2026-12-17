use shared_model::{Node, NodeKind};
use graph_reader::contracts::rows::t_node;
use explore_render_fixtures::*;
use graph_data::GraphError;
use tool_protocol::ProjectHandle;
use tool_explore_budget::ExploreAllocation;
use tool_explore_flow::ExploreFlow;
use tool_explore_render::*;
use project_fake::FakeProject;
#[test]
fn no_allocated_files_does_not_hide_a_pending_graph_error() {
    let project = project_fake::FakeProject::new("/fixture");
    let g = gather();
    let flow = ExploreFlow::default();
    project.record_error(GraphError::ReadOnly);
    assert!(render_explore_files(
        &context(&project, &g, &flow),
        &[],
        &ExploreAllocation::default(),
        0,
        100,
        &mut None
    )
    .is_err());
}
#[test]
fn a_retained_section_carries_only_the_source_that_was_rendered() {
    let dir = shared::test_support::TempDir::new("render");
    let mut project = FakeProject::new(&dir.path);
    let g = gather();
    let flow = ExploreFlow::default();
    std::fs::write(dir.join("a.ts"), "").unwrap();
    project.sources.insert(dir.join("a.ts"), "  alpha();\r\n  beta();\r", 1000);
    let allocation = ExploreAllocation { allowances: vec![("a.ts".into(), 1000)], ..Default::default() };
    let out = render_explore_files(
        &context(&project, &g, &flow),
        &[group(vec![Node { file_path: "a.ts".into(), end_line: 2, ..t_node("alpha", NodeKind::Function) }])],
        &allocation,
        0,
        10_000,
        &mut None,
    )
    .unwrap();
    assert_eq!(out.sections.len(), 1);
    assert_eq!(out.files_included, 1);
    assert_eq!(out.sections[0].ranges.len(), 1);
    assert!(out.sections[0].body.contains("1\t  alpha();\r"));
}

#[test]
fn a_funded_file_that_cannot_be_read_fails_the_answer() {
    let project = FakeProject::new("/fixture");
    let g = gather();
    let flow = ExploreFlow::default();
    let allocation = ExploreAllocation { allowances: vec![("a.ts".into(), 1000)], ..Default::default() };
    assert!(render_explore_files(
        &context(&project, &g, &flow),
        &[group(vec![Node { file_path: "a.ts".into(), end_line: 2, ..t_node("alpha", NodeKind::Function) }])],
        &allocation,
        0,
        10000,
        &mut None
    )
    .is_err());
}
