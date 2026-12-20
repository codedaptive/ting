// codechi:test rit
use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_state::ClientState;
use super::record_outcome::record_outcome;
use ::builder::EnsureOutcome;

fn state() -> ClientState {
    ClientState::new(Duration::from_millis(200))
}

fn ask(path: &str, anchor: Option<&str>) -> BuildAsk {
    BuildAsk { project_path: path.into(), anchor_root: anchor.map(str::to_string), folder: None }
}

#[test]
fn none_and_a_stopping_client_record_nothing() {
    let mut state = state();
    record_outcome(&mut state, &EnsureOutcome::NoIndex { worktree: None, unbuilt: None }, ask("/x/r", None));
    state.stopping = true;
    record_outcome(&mut state, &EnsureOutcome::Ready { root: "/x/r".into() }, ask("/x/r", None));
    assert!(state.held.is_empty() && state.building.is_empty());
}
