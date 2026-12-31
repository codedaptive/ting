// codechi:test rit
use super::super::super::flow::ExploreFlow;
use super::super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn payable_lower_files_keep_their_source_and_header_reservations() {
    let fixture = TestProject::with_rows("owed", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let first = group(vec![]);
    let mut second = group(vec![]);
    second.path = "b.ts".into();
    let need = 1000 + section_overhead(&ctx, &second);
    let files = [first, second];
    let a = ExploreAllocation {
        allowances: vec![("a.ts".into(), 1000), ("b.ts".into(), 1000)],
        ..Default::default()
    };
    assert_eq!(owed_file_reservations(&ctx, &files, &a, 0, None), need);
    assert_eq!(owed_file_reservations(&ctx, &files, &a, 0, Some(10)), 0);
}
