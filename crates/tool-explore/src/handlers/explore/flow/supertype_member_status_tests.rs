// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_opaque_protocol_is_unknown_not_a_proven_missing_member() {
    let mut protocol = sym("Protocol", 1, 2);
    protocol.kind = NodeKind::Protocol;
    let fixture = TestProject::with_rows("opaque", &[protocol], &[], &[], false);
    let project = fixture.open();
    assert!(
        supertype_member_status(&project, "Protocol", "run", true) == MemberDeclaration::Unknown
    );
}
#[test]
fn rit_a_real_declared_member_is_recognized() {
    let mut protocol = sym("Protocol", 1, 5);
    protocol.kind = NodeKind::Interface;
    let mut method = sym("run", 2, 2);
    method.kind = NodeKind::Method;
    let fixture = TestProject::with_rows(
        "declared",
        &[protocol, method],
        &[edge("Protocol", "run", EdgeKind::Contains)],
        &[],
        false,
    );
    assert!(
        supertype_member_status(&fixture.open(), "Protocol", "run", true)
            == MemberDeclaration::Declared
    );
}
