use super::fixture::write_lock;
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;
use server_host_proxy::daemon::ServerLock;
use server_host_proxy::daemon::ServerPaths;
use server_host_launch::control::{stop_server, StopOutcome, StopReport};
use std::time::Duration;

// A server is never stopped here: the only servers this process can run are in this process. Stopping a real
// one is `validation_daemon_shows_the_server_and_stop_ends_it` in tests/validation/server/server_process.rs.

const GRACE: Duration = Duration::from_millis(200);

#[test]
fn no_lock_a_copied_lock_or_a_dead_holder_is_not_running() {
    let tmp = TempDir::new("stop-none");
    let paths = ServerPaths::for_state_dir(&server_host_proxy::daemon::TING, &tmp.path).unwrap();
    assert_eq!(
        stop_server(&paths, None, GRACE),
        StopReport { outcome: StopOutcome::NotRunning, pid: None, version: None }
    );
    let dead = write_lock(&paths, dead_pid(), "1.0.0");
    assert_eq!(
        stop_server(&paths, None, GRACE),
        StopReport { outcome: StopOutcome::NotRunning, pid: Some(dead.pid), version: Some("1.0.0".into()) }
    );
    let copied = ServerLock { pid: std::process::id(), state_id: "9:9".into(), ..dead };
    std::fs::write(&paths.pid_file, copied.encode()).unwrap();
    assert_eq!(stop_server(&paths, None, GRACE).outcome, StopOutcome::NotRunning);
}

#[test]
fn a_live_holder_that_does_not_answer_as_the_server_is_left_alone() {
    let tmp = TempDir::new("stop-unverified");
    let paths = ServerPaths::for_state_dir(&server_host_proxy::daemon::TING, &tmp.path).unwrap();
    let lock = write_lock(&paths, std::process::id(), "1.0.0");
    assert_eq!(
        stop_server(&paths, None, GRACE),
        StopReport { outcome: StopOutcome::Unverified, pid: Some(lock.pid), version: Some("1.0.0".into()) }
    );
    assert!(paths.pid_file.exists());
}
