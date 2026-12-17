// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::Provenance;
use ::tool_support::project::test_project::TestProject;
#[test]
fn rit_two_node_synthesized_links_survive_without_a_three_node_flow() {
    let a = sym("alpha", 1, 2);
    let b = sym("beta", 3, 4);
    let mut e = edge("alpha", "beta", EdgeKind::Calls);
    e.provenance = Some(Provenance::Heuristic);
    e.metadata = Some(
        serde_json::from_value(serde_json::json!({"synthesizedBy":"callback", "via":"register"}))
            .unwrap(),
    );
    let fixture = TestProject::with_rows("synth-links", &[a.clone(), b.clone()], &[e], &[], false);
    let flow = ExploreFlow {
        named: vec![a, b],
        ..Default::default()
    };
    let lines = collect_synth_links(&fixture.open(), &flow, false, None);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains("dynamic: callback via `register`"));
}
