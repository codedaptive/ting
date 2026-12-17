// codechi:test rit
use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_state::ClientState;
use super::record_outcome::record_outcome;
use ::builder::EnsureOutcome;
use ::builder::UnbuiltDirectory;

fn state() -> ClientState {
    ClientState::new(Duration::from_millis(200))
}

fn ask(path: &str, anchor: Option<&str>) -> BuildAsk {
    BuildAsk { open: false, project_path: path.into(), anchor_root: anchor.map(str::to_string), folder: None }
}

fn key(root: &str, folder: Option<&str>) -> (String, Option<String>) {
    (root.into(), folder.map(str::to_string))
}

#[test]
fn ready_is_held_and_no_longer_building() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/r".into() }, ask("/x/r/src", None));
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, ask("/x/r", None));
    assert_eq!(state.held.get(&key("/x/r", None)), Some(&key("/x/r", None)));
    assert!(state.building.is_empty());
}

// The answer is recorded under the folder the ensure named (SPEC rule 39): one folder's answer leaves the other's.
#[test]
fn each_answer_is_recorded_under_the_folder_asked() {
    let mut state = state();
    let alt = BuildAsk { folder: Some("cg-alt".into()), ..ask("/x/r", None) };
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/r".into() }, ask("/x/r", None));
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/r".into() }, alt.clone());
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, alt);
    assert_eq!(state.held.get(&key("/x/r", Some("cg-alt"))), Some(&key("/x/r", Some("cg-alt"))));
    assert!(!state.held.contains_key(&key("/x/r", None)));
    assert_eq!(state.building, vec![(key("/x/r", None), ask("/x/r", None))]);
}

#[test]
fn building_keeps_the_calls_path_and_anchor_newest_last() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/a".into() }, ask("/x/a/sub", Some("/x/a")));
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/b".into() }, ask("/x/b", None));
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/x/a".into() }, ask("/x/a/other", Some("/x/a")));
    let keys: Vec<&str> = state.building.iter().map(|(k, _)| k.0.as_str()).collect();
    assert_eq!(keys, vec!["/x/b", "/x/a"]);
    assert_eq!(state.building[1].1, ask("/x/a/other", Some("/x/a")));
}

#[test]
fn past_256_builds_the_oldest_is_dropped() {
    let mut state = state();
    for n in 0..257 {
        record_outcome(&mut state, &EnsureOutcome::Building { root: format!("/x/{n}") }, ask(&format!("/x/{n}"), None));
    }
    assert_eq!(state.building.len(), 256);
    assert_eq!(state.building[0].0, key("/x/1", None));
}

#[test]
fn none_metadata_does_not_change_held_or_building_roots() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/held".into() }, ask("/held", None));
    record_outcome(&mut state, &EnsureOutcome::Building { root: "/building".into() }, ask("/building/src", Some("/building")));
    let held = state.held.clone();
    let building = state.building.clone();
    let outcome = EnsureOutcome::NoIndex {
        worktree: Some("/worktree".into()),
        unbuilt: Some(UnbuiltDirectory { root: "/directory".into(), unsafe_reason: Some("your home directory".into()) }),
    };
    record_outcome(&mut state, &outcome, ask("/directory/sub", Some("/directory")));
    assert_eq!(state.held, held);
    assert_eq!(state.building, building);
}

#[test]
fn none_and_a_stopping_client_record_nothing() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::NoIndex { worktree: None, unbuilt: None }, ask("/x/r", None));
    state.stopping = true;
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, ask("/x/r", None));
    assert!(state.held.is_empty() && state.building.is_empty());
}

#[test]
fn unflagged_ready_keeps_open_only_for_an_existing_hold() {
    let mut state = state();
    let ready = EnsureOutcome::Ready { root: "/x/r".into() };
    let root = key("/x/r", None);
    for (open, expected) in [(false, false), (true, true), (false, true)] {
        record_outcome(&mut state, &ready, BuildAsk { open, ..ask("/x/r/src", None) });
        assert_eq!(state.open_held.contains(&root), expected, "open={open}, expected={expected}");
    }
    state.held.remove(&root);
    record_outcome(&mut state, &ready, ask("/x/r", None));
    assert!(!state.open_held.contains(&root));
}
