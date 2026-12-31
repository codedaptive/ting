// codechi:test rit
use super::{Daemon, DaemonStartError, ServerPaths};
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

pub fn engine() -> Engine {
    Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    )
}

pub(super) struct MaintenanceBuilder {
    pub calls: std::sync::atomic::AtomicUsize,
    pub entered: std::sync::mpsc::Sender<()>,
    pub release: Option<std::sync::Mutex<std::sync::mpsc::Receiver<()>>>,
    pub dropped: Option<std::sync::mpsc::Sender<()>>,
}

impl crate::builder::ProjectBuilder for MaintenanceBuilder {
    fn ensure(&self, _: &std::path::Path, _: &std::path::Path) -> crate::builder::ProjectEnsureOutcome {
        Default::default()
    }
    fn release(&self, _: &std::path::Path) {}
    fn stop(&self) {}
    fn run_maintenance(&self) -> Option<Result<::builder::MaintenanceReport, ::watch_sync::WatchSyncError>> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.entered.send(()).unwrap();
        if let Some(release) = &self.release {
            let _ = release.lock().unwrap().recv();
        }
        Some(Ok(::builder::MaintenanceReport { steps: vec![] }))
    }
}

impl Drop for MaintenanceBuilder {
    fn drop(&mut self) {
        if let Some(dropped) = &self.dropped {
            let _ = dropped.send(());
        }
    }
}

pub(super) fn seed_overdue(path: &std::path::Path) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let finish = now - 49 * 60 * 60 * 1000;
    crate::maintenance::append_window_record(path, &crate::maintenance::WindowRecord {
        started_at: finish, finished_at: finish, steps: vec![], error: None,
    }).unwrap();
}

#[test]
fn fresh_builder_starts_no_window_and_stops() {
    let _measurement = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-maintenance-fresh");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let (entered, _received) = std::sync::mpsc::channel();
    let fake = std::sync::Arc::new(MaintenanceBuilder {
        calls: std::sync::atomic::AtomicUsize::new(0), entered, release: None, dropped: None,
    });
    let engine = engine().with_builder(fake.clone());
    let before = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let daemon = Daemon::start(&paths, engine, "1", None).unwrap();
    assert!(daemon.engine.last_call.at() >= before);
    daemon.stop();
    assert_eq!(fake.calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(!tmp.join(crate::maintenance::MAINTENANCE_RECORD_FILE).exists());
}

#[test]
fn overdue_builder_runs_one_window_and_appends_a_record() {
    let _measurement = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-maintenance-overdue");
    seed_overdue(&tmp.path);
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let (entered, received) = std::sync::mpsc::channel();
    let fake = std::sync::Arc::new(MaintenanceBuilder {
        calls: std::sync::atomic::AtomicUsize::new(0), entered, release: None, dropped: None,
    });
    let daemon = Daemon::start(&paths, engine().with_builder(fake.clone()), "1", None).unwrap();
    received.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
    let path = tmp.join(crate::maintenance::MAINTENANCE_RECORD_FILE);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while std::fs::read_to_string(&path).unwrap().lines().count() < 2 && std::time::Instant::now() < deadline {
        std::thread::yield_now();
    }
    daemon.stop();
    let records = std::fs::read_to_string(path).unwrap();
    assert_eq!(records.lines().count(), 2);
    assert_eq!(fake.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    let last: crate::maintenance::WindowRecord = serde_json::from_str(records.lines().last().unwrap()).unwrap();
    assert!(last.finished_at > 0);
    assert!(last.steps.is_empty());
    assert!(last.error.is_none());
}

#[test]
fn a_second_server_is_refused_before_pid_takeover() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-taken");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let first = Daemon::start(&paths, engine(), "1", None).unwrap();
    let refused = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    assert!(matches!(refused, DaemonStartError::Failed(_)));
    assert!(refused.to_string().contains(&format!("port {}", first.http_port.unwrap())));
    assert_eq!(std::fs::read_to_string(&paths.pid_file).unwrap(), first.lock.encode());
    first.stop();
}

#[test]
fn a_failed_bind_leaves_no_lock_behind() {
    let tmp = TempDir::new("daemon-nobind");
    let mut paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    paths.sockets = vec![tmp.join("missing/dir/server.sock")];
    let err = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    assert!(
        err.to_string()
            .starts_with("Cannot listen on the server socket"),
        "{err}"
    );
    assert!(!paths.pid_file.exists());
}

#[test]
fn unreadable_port_leaves_socket_and_pid_untouched() {
    let tmp = TempDir::new("daemon-bad-port");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    std::fs::write(&paths.http_port_file, "invalid").unwrap();
    std::fs::write(&paths.pid_file, "holder").unwrap();
    let err = Daemon::start(&paths, engine(), "1", None).err().unwrap();
    assert!(err.to_string().contains("http-port"), "{err}");
    assert_eq!(std::fs::read_to_string(&paths.pid_file).unwrap(), "holder");
    assert!(!paths.sockets[0].exists());
}
