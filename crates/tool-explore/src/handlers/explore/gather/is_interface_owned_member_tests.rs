// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_only_an_indexed_interface_owner_marks_a_member_as_a_signature() {
    let mut i = sym("Shape", 1, 8);
    i.kind = NodeKind::Interface;
    let mut m = sym("run", 2, 2);
    m.kind = NodeKind::Method;
    let fixture = TestProject::with_rows(
        "interface-owner",
        &[i, m.clone()],
        &[edge("Shape", "run", EdgeKind::Contains)],
        &[],
        false,
    );
    assert!(is_interface_owned_member(&fixture.open(), &m));
    assert!(!is_interface_owned_member(
        &fixture.open(),
        &sym("other", 3, 4)
    ));
}
