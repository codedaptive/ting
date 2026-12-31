// codechi:test rit
use super::super::explore_render_fixture_tests::{context, gather, sym};
use super::adaptive_fixture_tests::roles;
use super::*;
use ::shared::NodeKind;
use crate::handlers::explore::flow::ExploreFlow;
use ::tool_support::project::test_project::TestProject;
#[test]
fn exact_named_spine_bridge_unique_and_named_base_priorities_are_preserved() {
    let fixture = TestProject::with_rows("adaptive-priority", &[], &[], &[], false);
    let project = fixture.open();
    let mut g = gather();
    g.exact_ids.insert("exact".into());
    let mut flow = ExploreFlow::default();
    flow.unique_ids.insert("unique".into());
    let ctx = context(&project, &g, &flow);
    let roles = roles(&["spine", "bridge"], &["spine", "base"], true, true);
    for (name, expected) in [
        ("exact", 0),
        ("spine", 1),
        ("bridge", 2),
        ("unique", 3),
        ("base", 4),
        ("incidental", 99),
    ] {
        assert_eq!(
            adaptive_body_priority(&ctx, &roles, &sym(name, 1, 2)),
            expected,
            "{name}"
        );
    }
    let mut structural = sym("exact", 1, 2);
    structural.kind = NodeKind::Class;
    assert_eq!(adaptive_body_priority(&ctx, &roles, &structural), 99);
}
