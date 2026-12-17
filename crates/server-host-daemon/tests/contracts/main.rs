use server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use server_core_tools::protocol::ToolRegistry;
use server_host_daemon::daemon::Daemon;
use ccsrv_daemon::{DaemonStartError, ServerLock, ServerPaths};
use server_host_proxy::daemon::TING;
use server_host_session::engine::Engine;
use shared::test_support::TempDir;

fn engine() -> Engine {
    Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
}

#[test]
fn a_second_server_reports_the_live_holder_and_preserves_its_lock() {
    let tmp = TempDir::new("daemon-taken");
    let paths = ServerPaths::for_state_dir(&TING, &tmp.path).unwrap();
    let lock = ServerLock {
        pid: std::process::id(),
        version: "1".into(),
        socket_path: paths.sockets[0].display().to_string(),
        started_at: 1,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let refused = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    let DaemonStartError::LockHeld { existing: Some(holder), contents: Some(text) } = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(holder, lock);
    assert_eq!(text, lock.encode());
    assert_eq!(std::fs::read_to_string(paths.pid_file).unwrap(), text);
}

#[test]
fn a_failed_bind_leaves_no_lock_behind() {
    let tmp = TempDir::new("daemon-nobind");
    let mut paths = ServerPaths::for_state_dir(&TING, &tmp.path).unwrap();
    paths.sockets = vec![tmp.join("missing/dir/server.sock")];
    let err = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    assert!(err.to_string().starts_with("Cannot listen on the server socket"), "{err}");
    assert!(!paths.pid_file.exists());
}
