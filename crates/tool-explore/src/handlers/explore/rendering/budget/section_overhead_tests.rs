// codechi:test rit
use super::super::super::flow::ExploreFlow;
use super::super::explore_render_fixture_tests::*;
use super::*;
use ::tool_support::project::test_project::TestProject;
#[test]
fn overhead_counts_the_file_header_fence_and_language_without_source() {
    let fixture = TestProject::with_rows("overhead", &[], &[], &[], false);
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let ctx = context(&project, &g, &flow);
    let f = group(vec![sym("alpha", 1, 2)]);
    let header = crate::explore::source::file_section_header("a.ts", "alpha(function)");
    assert_eq!(
        section_overhead(&ctx, &f),
        header.encode_utf16().count() + 2 + "typescript".len() + 11
    );
}
