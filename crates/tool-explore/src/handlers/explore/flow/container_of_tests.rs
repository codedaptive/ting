// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_lexical_owner_comes_from_contains_not_a_call_edge() {
    let mut class = sym("Owner", 1, 10);
    class.kind = NodeKind::Class;
    let child = sym("run", 2, 3);
    let fixture = TestProject::with_rows(
        "container",
        &[class, child.clone()],
        &[edge("Owner", "run", EdgeKind::Contains)],
        &[],
        false,
    );
    assert_eq!(container_of(&fixture.open(), &child).unwrap().name, "Owner");
}
