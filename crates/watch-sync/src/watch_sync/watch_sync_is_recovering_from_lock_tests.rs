// codechi:test rit
use super::watch_sync_test_support::{scripted, started};
use ::repo_state::git::temp_dir;

#[test]
fn says_what_the_state_says() {
    let root = temp_dir("is-recovering");
    let (runner, _, _) = scripted(vec![], None);
    let (sync, _) = started(&root, runner);
    assert!(!sync.is_recovering_from_lock());
    sync.shared.state.lock().unwrap().recovering = true;
    assert!(sync.is_recovering_from_lock());
}
