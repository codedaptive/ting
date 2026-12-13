use super::probe_server;
use super::test_server::{start, write_lock};
use crate::daemon::ServerPaths;
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;

#[test]
fn only_a_live_server_that_answers_as_its_lock_says_is_found() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("probe-server");
    let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
    assert_eq!(probe_server(&paths), None);
    write_lock(&paths, dead_pid(), "1.0.0");
    assert_eq!(probe_server(&paths), None);
    write_lock(&paths, std::process::id(), "1.0.0");
    assert_eq!(probe_server(&paths), None);
    std::fs::remove_file(&paths.pid_file).unwrap();
    let daemon = start(&paths, "1.0.0");
    assert_eq!(probe_server(&paths), Some(daemon.lock.clone()));
    daemon.stop();
}
