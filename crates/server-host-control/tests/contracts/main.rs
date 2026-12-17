use host_lock_rebuild::control::ReleaseOutcome;
use server_host_control::control::{request_project_release, request_project_seed};
use ccsrv_daemon::ServerPaths;
use server_host_proxy::daemon::TING;
use shared::test_support::TempDir;
use std::time::Duration;

#[test]
fn a_missing_server_leaves_release_and_seed_to_the_caller() {
    let tmp = TempDir::new("no-server");
    let paths = ServerPaths::for_state_dir(&TING, &tmp.path).unwrap();
    let wait = Duration::from_millis(200);
    let root = tmp.join("repo");
    assert_eq!(request_project_release(&paths, &root, wait), ReleaseOutcome::NoServer);
    assert!(request_project_seed(&paths, &root, Some(".custom"), wait).is_none());
    assert!(!paths.pid_file.exists());
}
