// codechi:test rit
use std::sync::mpsc::RecvTimeoutError;

use super::watch_sync_test_support::{scripted, started, WAIT};
use ::repo_state::git::temp_dir;

#[test]
fn dropping_the_handle_ends_the_driver() {
    let root = temp_dir("watch-sync-drop");
    let (runner, calls, _) = scripted(vec![], None);
    let (sync, _) = started(&root, runner);
    drop(sync);
    assert_eq!(calls.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected), "the runner was dropped with the driver");
}
