// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_at_most_one_unnamed_bridge_connects_the_co_named_definitions() {
    let a = sym("alpha", 1, 2);
    let b = sym("beta", 5, 6);
    let x = sym("bridge", 3, 4);
    let fixture = TestProject::with_rows(
        "longest",
        &[a.clone(), x, b.clone()],
        &[
            edge("alpha", "bridge", EdgeKind::Calls),
            edge("bridge", "beta", EdgeKind::Calls),
        ],
        &[],
        false,
    );
    let project = fixture.open();
    let named = std::collections::HashSet::from(["alpha".into(), "beta".into()]);
    let chain = longest_named_chain(project.graph(), &[a, b], &named);
    assert_eq!(
        chain
            .iter()
            .map(|s| s.node.name.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "bridge", "beta"]
    );
}
