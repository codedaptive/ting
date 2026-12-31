// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use ::store::StoreError;
use ::tool_support::project::test_project::TestProject;
#[test]
fn no_allocated_files_does_not_hide_a_pending_graph_error() {
    let fixture = TestProject::with_rows("render-error", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    project.graph().record_error(StoreError::ReadOnly);
    assert!(render_explore_files(
        &context(&project, &g, &flow),
        &[],
        &ExploreAllocation::default(),
        0,
        100,
        &mut None,
        &|_| false,
    )
    .is_err());
}
#[test]
fn rit_a_retained_section_carries_only_the_source_that_was_rendered() {
    let fixture = TestProject::with_rows("render-delivery", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    std::fs::write(fixture.root().join("a.ts"), "  alpha();\r\n  beta();\r").unwrap();
    let allocation = ExploreAllocation {
        allowances: vec![("a.ts".into(), 1000)],
        ..Default::default()
    };
    let out = render_explore_files(
        &context(&project, &g, &flow),
        &[group(vec![sym("alpha", 1, 2)])],
        &allocation,
        0,
        10_000,
        &mut None,
        &|_| false,
    )
    .unwrap();
    assert_eq!(out.sections.len(), 1);
    assert_eq!(out.files_included, 1);
    assert_eq!(out.sections[0].ranges.len(), 1);
    assert!(out.sections[0].body.contains("1\t  alpha();\r"));
}
