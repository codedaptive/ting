// codechi:test rit
use super::{
    build_explore_prefix::build_explore_prefix,
    explore_test_fixture::{context, gather, project},
    flow::ExploreFlow,
};
#[test]
fn rit_the_source_guarantee_is_the_pinned_mcp_text() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let text = build_explore_prefix(&context(&project, &g, &flow), None, "", &|_| true)
        .unwrap()
        .lines
        .join("\n");
    assert!(text.starts_with("**Exploration: alphaFlow**\n\n"));
    assert!(text.contains(
        "**Source Code**\n\n> The code below is the **verbatim, current on-disk source**"
    ));
    assert!(text.contains(
        "Treat each block as a Read you have already performed: do not Read a file shown here."
    ));
}
#[test]
fn rit_a_nonempty_flow_precedes_the_heading_and_moves_the_summary_slot() {
    let fixture = project();
    let project = fixture.open();
    let g = gather();
    let flow = ExploreFlow::default();
    let prefix = build_explore_prefix(
        &context(&project, &g, &flow),
        None,
        "**Flow**\n\n1. alphaFlow\n",
        &|_| true,
    )
    .unwrap();
    assert_eq!(prefix.summary_index, 3);
    assert!(prefix
        .lines
        .join("\n")
        .starts_with("**Flow**\n\n1. alphaFlow\n**Exploration: alphaFlow**"));
}
