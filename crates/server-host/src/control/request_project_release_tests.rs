use super::test_server::start;
use super::request_project_release;
use ::host_lock::control::ReleaseOutcome;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;
use std::time::Duration;

#[test]
fn the_server_releases_the_root_and_without_one_there_is_no_server() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("release");
    let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
    let wait = Duration::from_secs(5);
    assert_eq!(
        request_project_release(&paths, &tmp.path, wait),
        ReleaseOutcome::NoServer
    );
    let daemon = start(&paths, "1.0.0");
    assert_eq!(
        request_project_release(&paths, &tmp.path, wait),
        ReleaseOutcome::Released
    );
    daemon.stop();
    assert_eq!(
        request_project_release(&paths, &tmp.path, wait),
        ReleaseOutcome::NoServer
    );
}
