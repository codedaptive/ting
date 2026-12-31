// codechi:test rit
use super::super::super::flow::ExploreFlow;
use super::super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn spending_and_pending_file_reservations_bound_the_current_file() {
    let fixture = TestProject::with_rows("file-budget", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let files = [group(vec![])];
    let a = ExploreAllocation {
        allowances: vec![("a.ts".into(), 1000)],
        ..Default::default()
    };
    let l = ledger(vec![], 2000);
    let b = file_render_budget(&ctx, &files, &a, &l, 0, 1000);
    assert_eq!(b.allowance, 1000);
    assert_eq!(b.remaining_render, 2000);
    assert!(b.funded <= 2000 - section_overhead(&ctx, &files[0]));
}
