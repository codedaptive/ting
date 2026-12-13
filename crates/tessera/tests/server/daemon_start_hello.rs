//! A daemon publishes its lock and greets a local connection.

use super::fixture::TempDir;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::server_host::daemon::{Daemon, ServerHello, ServerLock, ServerPaths};
use ::server_host::engine::Engine;
use ::server_host::local_ipc::LocalStream;
use std::io::{BufRead, BufReader};

#[test]
fn takes_the_lock_listens_and_greets_every_connection_with_its_hello() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-start");
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, &tmp.path).unwrap();
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let daemon = Daemon::start(&paths, engine, "9.9.9", None).unwrap();
    assert_eq!(daemon.socket_path, paths.sockets[0]);
    let lock = ServerLock::decode(&std::fs::read_to_string(&paths.pid_file).unwrap()).unwrap();
    assert_eq!(lock, daemon.lock);
    assert_eq!(
        (lock.pid, lock.version.as_str()),
        (std::process::id(), "9.9.9")
    );
    assert_eq!(lock.socket_path, daemon.socket_path.to_str().unwrap());
    assert_eq!(lock.state_id, paths.state_id);
    let mut line = String::new();
    BufReader::new(LocalStream::connect(&daemon.socket_path).unwrap())
        .read_line(&mut line)
        .unwrap();
    let hello: ServerHello = serde_json::from_str(&line).unwrap();
    assert_eq!(
        hello,
        ServerHello {
            ccting: "9.9.9".into(),
            pid: lock.pid,
            socket_path: lock.socket_path,
            protocol: 1
        }
    );
    daemon.stop();
}
