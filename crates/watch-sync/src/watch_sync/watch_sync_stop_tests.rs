// codechi:test rit
use super::watch_sync_test_support::{scripted, started};
use ::repo_state::git::temp_dir;

#[test]
fn ends_both_threads_and_is_idempotent() {
    let root = temp_dir("watch-sync-stop");
    let (runner, _, _) = scripted(vec![], None);
    let (mut sync, _) = started(&root, runner);
    sync.stop();
    assert!(sync.driver.is_none());
    assert!(sync.shared.watcher.lock().unwrap().is_none());
    sync.stop();
}

#[test]
fn a_stopped_handle_is_not_rearmed() {
    let root = temp_dir("watch-sync-stop-rearm");
    let (runner, _, _) = scripted(vec![], None);
    let (mut sync, _) = started(&root, runner);
    sync.shared.state.lock().unwrap().degrade("held".into(), true);
    sync.stop();
    assert!(!sync.rearm_after_lock_contention(), "no watcher may start without a driver");
    assert!(sync.shared.watcher.lock().unwrap().is_none());
    assert_eq!(sync.degraded_reason().as_deref(), Some("held"), "the reason stays readable");
}
