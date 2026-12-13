//! A daemon publishes its lock and greets a local connection.

use super::fixture::TempDir;
use ::server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use ::server_core_tools::protocol::ToolRegistry;
use ::server_host_daemon::daemon::{Daemon, ServerHello, ServerLock, ServerPaths};
use ::server_host_session::engine::Engine;
use ::ccsrv_ipc::LocalStream;
use std::io::{BufRead, BufReader};

pub(crate) fn takes_the_lock_listens_and_greets_every_connection_with_its_hello() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-start");
    let paths = ServerPaths::for_state_dir(&::server_host_daemon::daemon::TING, &tmp.path).unwrap();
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
    let hello = ServerHello::parse(&line, &::server_host_daemon::daemon::TING).unwrap();
    assert_eq!(
        hello,
        ServerHello {
            version: "9.9.9".into(),
            pid: lock.pid,
            socket_path: lock.socket_path,
            protocol: 1
        }
    );
    daemon.stop();
}
