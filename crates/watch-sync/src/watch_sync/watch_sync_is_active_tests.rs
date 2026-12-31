// codechi:test rit
use super::watch_sync_test_support::{scripted, started};
use ::repo_state::git::temp_dir;

#[test]
fn active_while_watching_and_not_degraded() {
    let root = temp_dir("is-active");
    let (runner, _, _) = scripted(vec![], None);
    let (mut sync, _) = started(&root, runner);
    assert!(sync.is_active());
    sync.shared.state.lock().unwrap().stopped = true;
    assert!(!sync.is_active());
    sync.shared.state.lock().unwrap().stopped = false;
    sync.stop();
    assert!(!sync.is_active(), "no watcher after a stop");
}
