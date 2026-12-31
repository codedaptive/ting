// codechi:test rit
use super::{
    build_explore_with_capabilities::build_explore_with_capabilities, explore_test_fixture::project,
};
#[test]
fn rit_a_capability_does_not_change_source_or_emission_when_no_hint_is_needed() {
    let fixture = project();
    let project = fixture.open();
    let args = serde_json::Map::new();
    let plain = build_explore_with_capabilities(&project, "alphaFlow", &args, None, false).unwrap();
    let listed = build_explore_with_capabilities(&project, "alphaFlow", &args, None, true).unwrap();
    assert_eq!(plain.text, listed.text);
    assert_eq!(plain.emission, listed.emission);
}
