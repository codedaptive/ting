// codechi:test rit
use super::watch_sync_test_support::{scripted, started};
use ::repo_state::git::temp_dir;

#[test]
fn healthy_is_none_and_the_drivers_own_reason_comes_first() {
    let root = temp_dir("degraded-reason");
    let (runner, _, _) = scripted(vec![], None);
    let (sync, _) = started(&root, runner);
    assert_eq!(sync.degraded_reason(), None);
    sync.shared.state.lock().unwrap().degraded = Some("held".into());
    assert_eq!(sync.degraded_reason().as_deref(), Some("held"));
}
