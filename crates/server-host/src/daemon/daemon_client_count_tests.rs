#![cfg(unix)]

use super::daemon_start_tests::engine;
use super::{Daemon, ServerPaths};
use ::shared::test_repo::TempDir;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

fn wait_for(daemon: &Daemon, count: usize) {
    // A hang guard, not a timing claim: the count drops when the connection's thread sees EOF, which a loaded
    // machine can delay by seconds.
    let deadline = Instant::now() + Duration::from_secs(10);
    while daemon.client_count() != count && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(daemon.client_count(), count);
}

#[test]
fn counts_connections_while_they_are_served() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-count");
    let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
    let daemon = Daemon::start(&paths, engine(), "1", None).unwrap();
    assert_eq!(daemon.client_count(), 0);
    let a = UnixStream::connect(&daemon.socket_path).unwrap();
    let b = UnixStream::connect(&daemon.socket_path).unwrap();
    wait_for(&daemon, 2);
    // Shut down before dropping: a child process spawned by a concurrent test can inherit a copy of the socket,
    // and a drop alone then sends no EOF until that child exits.
    a.shutdown(Shutdown::Both).unwrap();
    drop(a);
    wait_for(&daemon, 1);
    b.shutdown(Shutdown::Both).unwrap();
    drop(b);
    wait_for(&daemon, 0);
    daemon.stop();
}
