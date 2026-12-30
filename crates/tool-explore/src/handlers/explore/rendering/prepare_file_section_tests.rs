// codechi:test rit
use super::super::flow::ExploreFlow;
use super::explore_render_fixture_tests::*;
use super::*;
use crate::explore::session::ExploreLineRange;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_only_matching_proven_disk_identity_suppresses_and_edits_reserve() {
    let fixture = TestProject::with_rows("prepare-prior", &[], &[], &[], false);
    let project = fixture.open();
    let text = "  alpha();\r\n".repeat(10);
    std::fs::write(fixture.root().join("a.ts"), &text).unwrap();
    let g = gather();
    let flow = ExploreFlow::default();
    let group = group(vec![sym("alpha", 1, 10)]);
    let prior_state = matching_prior(&text, 10);
    let mut ctx = context(&project, &g, &flow);
    ctx.prior = Some(&prior_state);
    let first = prepare_file_section(&ctx, &group, &budget(), &|_| false)
        .unwrap()
        .unwrap();
    assert!(first.body.is_empty());
    assert_eq!(first.covered, [ExploreLineRange { start: 1, end: 10 }]);
    let edited = text.replacen("alpha();", "changed();", 1);
    std::fs::write(fixture.root().join("a.ts"), &edited).unwrap();
    let changed = prepare_file_section(&ctx, &group, &budget(), &|_| false)
        .unwrap()
        .unwrap();
    assert!(!changed.body.is_empty());
    assert!(changed.covered.is_empty());
    let null = prior(&text, None, vec![ExploreLineRange { start: 1, end: 10 }]);
    ctx.prior = Some(&null);
    let unknown = prepare_file_section(&ctx, &group, &budget(), &|_| false)
        .unwrap()
        .unwrap();
    assert!(!unknown.body.is_empty());
}
#[test]
fn rit_a_two_line_proven_span_is_reserved_below_the_eight_line_floor() {
    let fixture = TestProject::with_rows("prepare-short", &[], &[], &[], false);
    let project = fixture.open();
    let text = "  alpha();\r\n  beta();\r";
    std::fs::write(fixture.root().join("a.ts"), text).unwrap();
    let g = gather();
    let flow = ExploreFlow::default();
    let group = group(vec![sym("alpha", 1, 2)]);
    let prior_state = matching_prior(text, 2);
    let mut ctx = context(&project, &g, &flow);
    ctx.prior = Some(&prior_state);
    let section = prepare_file_section(&ctx, &group, &budget(), &|_| false)
        .unwrap()
        .unwrap();
    assert!(!section.body.is_empty());
    assert!(section.covered.is_empty());
}
#[test]
fn source_missing_from_disk_is_a_failure_not_an_empty_section() {
    let fixture = TestProject::with_rows("prepare-missing", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    assert!(prepare_file_section(
        &context(&project, &g, &flow),
        &group(vec![]),
        &budget(),
        &|_| false,
    )
    .is_err());
}
