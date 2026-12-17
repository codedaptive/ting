use tool_protocol::Projects;
use ::server_core_projects::projects::OpenProjects;
use project_fake::open_fake_project;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_support::TempDir;
use server_builder_fake::RecordingBuilder;
use server_builder_api::ProjectBuilder;
use server_host_housekeeping::DaemonHousekeeping;
use server_host_session::engine::Engine;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

fn fake(first_none: bool) -> RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync> {
    let mut builder = RecordingBuilder::default();
    builder.take_holds = true;
    builder.first_none = first_none;
    builder
}

fn fixture(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let tmp = TempDir::new(tag);
    let root = tmp.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let db = ::store_location::database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, b"index").unwrap();
    let state = tmp.join("state");
    std::fs::create_dir_all(&state).unwrap();
    ::builder_registry::pin_project(&state, &root).unwrap();
    (tmp, root, state)
}

fn start(state: &Path, builder: Arc<RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>, idle: Option<Duration>) -> (Arc<Engine>, DaemonHousekeeping) {
    let hook = builder.clone();
    let projects = OpenProjects::new(open_fake_project(), idle)
        .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| hook.release(root)));
    let engine = Engine::new(ToolRegistry::new(), projects).with_builder(builder);
    let engine = Arc::new(engine);
    let jobs = DaemonHousekeeping::start(state, &engine, None);
    (engine, jobs)
}

#[test]
fn open_without_a_hold_is_retried_on_the_next_pass() {
    let (_tmp, root, state) = fixture("pinned-a1");
    let builder = Arc::new(fake(true));
    let (engine, jobs) = start(&state, builder.clone(), None);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !engine.projects.roots().contains(&root) {
        assert!(Instant::now() < deadline, "startup did not open the pin");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!builder.held.lock().unwrap().contains(&root));
    // The tick's opener pass is not waited for; `pinned_pass` waits for it, or runs the pass itself when the
    // tick's has not begun. Both can instead join the startup pass if it is still finishing; it has surely
    // ended by the second round.
    jobs.tick();
    jobs.pinned_pass();
    if builder.holds.lock().unwrap().len() < 2 {
        jobs.tick();
        jobs.pinned_pass();
    }
    assert!(builder.holds.lock().unwrap().len() >= 2);
    assert!(builder.held.lock().unwrap().contains(&root));
    assert!(engine.projects.roots().contains(&root));
    jobs.stop();
    engine.stop();
}

#[test]
fn stop_while_ensure_blocks_releases_a_late_hold() {
    let (_tmp, root, state) = fixture("pinned-a4");
    let (entered, waiting) = mpsc::channel();
    let (answer, blocked) = mpsc::channel();
    let (released, release_received) = mpsc::channel();
    let mut fake = fake(false);
    let blocked = Mutex::new(blocked);
    fake.before_ensure = Some(Box::new(move || {
        let _ = entered.send(());
        blocked.lock().unwrap().recv_timeout(Duration::from_secs(5)).unwrap();
    }));
    fake.on_release = Some(Box::new(move |root| { let _ = released.send(root.to_owned()); }));
    let builder = Arc::new(fake);
    let (engine, jobs) = start(&state, builder.clone(), None);
    waiting.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(!engine.projects.roots().contains(&root));
    jobs.stop();
    engine.stop();
    answer.send(()).unwrap();
    assert_eq!(release_received.recv_timeout(Duration::from_secs(5)).unwrap(), root);
    assert!(!engine.projects.roots().contains(&root));
    assert!(!builder.held.lock().unwrap().contains(&root));
    jobs.pinned_pass();
    assert!(!engine.projects.roots().contains(&root));
}

#[test]
fn idle_close_keeps_registry_pin_and_closes_unpinned_peer() {
    let (tmp, root, state) = fixture("pinned-idle");
    let builder = Arc::new(fake(false));
    let idle = Duration::from_secs(1);
    let (engine, jobs) = start(&state, builder, Some(idle));
    jobs.pinned_pass();
    let peer = tmp.join("peer");
    std::fs::create_dir_all(&peer).unwrap();
    engine.projects.open(&peer).unwrap();
    engine.projects.close_idle(Instant::now() + idle);
    assert_eq!(engine.projects.roots(), vec![root]);
    jobs.stop();
    engine.stop();
}
