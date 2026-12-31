// codechi:test zit
use super::super::rendering::explore_render_fixture_tests::edge;
use super::*;
use ::shared::EdgeKind;
use ::shared::Provenance;
#[test]
fn wiring_paths_outside_focus_are_hidden_without_losing_the_dynamic_explanation() {
    let mut e = edge("a", "b", EdgeKind::Calls);
    e.provenance = Some(Provenance::Heuristic);
    e.metadata = Some(serde_json::from_value(serde_json::json!({"synthesizedBy":"callback", "via":"register", "registeredAt":"other/a.ts:7"})).unwrap());
    assert_eq!(
        synth_edge_note(Some(&e), None).unwrap(),
        "dynamic: callback via `register` @other/a.ts:7"
    );
    assert_eq!(
        synth_edge_note(Some(&e), Some(&["src/".into()])).unwrap(),
        "dynamic: callback via `register`"
    );
}
