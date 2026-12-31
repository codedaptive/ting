// codechi:test rit
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn records_the_first_reason_calls_back_once_and_stops() {
    let root = temp_dir("degrade");
    let (mut state, emitted) = state_for(&root, Duration::from_millis(500));
    let reasons = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = reasons.clone();
    state.on_degraded = Some(Arc::new(move |r: &str| sink.lock().unwrap().push(r.to_string())));
    state.handle_change("a.rs", false, Instant::now());
    state.watched.insert(root.join("x"), root.join("x"));
    state.degrade("first");
    state.degrade("second");
    assert_eq!(reasons.lock().unwrap().clone(), ["first"]);
    assert_eq!(state.shared.degraded.lock().unwrap().as_deref(), Some("first"));
    assert!(state.stopped);
    assert!(state.watched.is_empty());
    assert_eq!(state.flush_at, None);
    state.tick(Instant::now() + Duration::from_secs(5));
    assert!(emitted.lock().unwrap().is_empty(), "a degraded watcher emits nothing more");
}
