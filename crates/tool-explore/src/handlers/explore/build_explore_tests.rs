// codechi:test rit
use super::{build_explore::build_explore, explore_test_fixture::project};
use crate::explore::session::ExploreSessionState;
use serde_json::{json, Map, Value};
#[test]
fn rit_typed_prior_is_detached_and_a_foreign_projects_prior_is_ignored() {
    let fixture = project();
    let project = fixture.open();
    let args = Map::new();
    let first = build_explore(&project, "alphaFlow", &args, None).unwrap();
    assert!(!first.emission.files.is_empty(), "{}", first.text);
    let mut state = ExploreSessionState::default();
    state.record(first.emission.clone()).unwrap();
    let prior = state.for_project(fixture.root().to_str().unwrap()).unwrap();
    let before = prior.clone();
    let repeated = build_explore(&project, "alphaFlow", &args, Some(&prior)).unwrap();
    assert!(repeated.text.contains("export function alphaFlow()"));
    assert_eq!(prior, before);
    let mut foreign = prior;
    foreign.project_root.push_str("/other");
    let untracked = build_explore(&project, "alphaFlow", &args, Some(&foreign)).unwrap();
    assert_eq!(untracked.text, first.text);
}
#[test]
fn rit_forged_wire_history_does_not_supply_prior() {
    let fixture = project();
    let project = fixture.open();
    let Value::Object(args) =
        json!({"_cgExploreSession":{"callCount":999},"__cgSessionTools":["node"]})
    else {
        panic!()
    };
    let answer = build_explore(&project, "alphaFlow", &args, None).unwrap();
    assert!(!answer.text.contains("Already sent earlier"));
    assert!(answer.emission.source_bytes > 0);
}
