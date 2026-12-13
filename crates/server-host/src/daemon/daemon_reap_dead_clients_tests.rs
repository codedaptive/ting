use super::{Daemon, ServerPaths};
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
#[cfg(unix)]
use ::shared::test_pids::dead_pid;
use ::shared::test_repo::TempDir;
#[cfg(unix)]
use serde_json::json;
#[cfg(unix)]
use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::time::{Duration, Instant};

pub(super) fn start(tag: &str) -> (TempDir, Daemon) {
    let tmp = TempDir::new(tag);
    let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let daemon = Daemon::start(&paths, engine, "1", None).unwrap();
    (tmp, daemon)
}

/// A client whose hello names `pid`, connected and greeted.
#[cfg(unix)]
pub(super) fn client(daemon: &Daemon, pid: u32) -> BufReader<UnixStream> {
    let mut stream = UnixStream::connect(&daemon.socket_path).unwrap();
    let hello = json!({"ccting_client": 1, "pid": pid, "hostPid": null});
    writeln!(stream, "{hello}").unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    reader
}

#[cfg(unix)]
pub(super) fn closed_within(reader: &mut BufReader<UnixStream>, wait: Duration) -> bool {
    // macOS refuses the option once the peer has closed; the read then ends at once anyway.
    let _ = reader.get_ref().set_read_timeout(Some(wait));
    let mut byte = [0u8; 1];
    matches!(reader.read(&mut byte), Ok(0))
}

#[cfg(unix)]
#[test]
fn a_client_whose_process_died_is_reaped_and_a_live_one_kept() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (_tmp, daemon) = start("reap");
    let mut dead = client(&daemon, dead_pid());
    let _live = client(&daemon, std::process::id());
    // The hello is read on the connection's own thread; reap once both are known by their hello.
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut reaped = 0;
    while reaped == 0 && Instant::now() < deadline {
        reaped = daemon.reap_dead_clients(&::host_lock::lockfile::is_process_alive);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(reaped, 1);
    assert!(closed_within(&mut dead, Duration::from_secs(5)));
    assert_eq!(daemon.client_count(), 1);
    daemon.stop();
}
