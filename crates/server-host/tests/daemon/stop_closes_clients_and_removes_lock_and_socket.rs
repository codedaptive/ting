// codechi:test zit
#![cfg(unix)]
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::shared::test_repo::TempDir;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::net::UnixStream;
use std::sync::{mpsc, Arc};
use std::time::Duration;

const GUARD: Duration = Duration::from_secs(5);

fn stop_with_timeout(daemon: &Arc<Daemon>) {
    let daemon = Arc::clone(daemon);
    let (stopped, stop_received) = mpsc::channel();
    std::thread::spawn(move || {
        daemon.stop();
        drop(daemon);
        stopped.send(()).unwrap();
    });
    stop_received.recv_timeout(GUARD).unwrap();
}

#[test]
fn closes_its_clients_and_removes_its_lock_and_socket() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-stop");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let daemon = Arc::new(Daemon::start(&paths, engine, "1", None).unwrap());
    let stream = UnixStream::connect(&daemon.socket_path).unwrap();
    stream.set_read_timeout(Some(GUARD)).unwrap();
    let mut client = BufReader::new(stream);
    let mut hello = String::new();
    client.read_line(&mut hello).unwrap();
    stop_with_timeout(&daemon);
    let mut rest = String::new();
    client.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "");
    assert!(!paths.pid_file.exists());
    assert!(!daemon.socket_path.exists());
    assert!(daemon.engine.projects.open(&tmp.path).is_err());
    stop_with_timeout(&daemon);
}
