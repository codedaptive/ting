use tool_protocol::Projects;
use ::server_core::projects::OpenProjects;
use project_fake::open_fake_project;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_housekeeping::DaemonHousekeeping;
use server_host_session::engine::Engine;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

struct FakeBuilder {
    ensures: AtomicUsize,
    first_none: bool,
    held: Mutex<HashSet<PathBuf>>,
    entered: Option<mpsc::Sender<()>>,
    answer: Option<Mutex<mpsc::Receiver<()>>>,
    released: Option<mpsc::Sender<PathBuf>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, root: &Path, _: &Path) -> ProjectEnsureOutcome {
        let call = self.ensures.fetch_add(1, Ordering::SeqCst);
        if let Some(entered) = &self.entered {
            let _ = entered.send(());
        }
        if let Some(answer) = &self.answer {
            answer.lock().unwrap().recv_timeout(Duration::from_secs(5)).unwrap();
        }
        if self.first_none && call == 0 {
            return ProjectEnsureOutcome::None { worktree: None, unbuilt: None };
        }
        self.held.lock().unwrap().insert(root.to_path_buf());
        ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
    }
    fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
        self.held.lock().unwrap().contains(root).then(|| ::builder::BuilderFreshness {
            root: root.to_string_lossy().into_owned(),
            watching: true,
            degraded_reason: None,
            recovering: false,
            pending_files: vec![],
        })
    }
    fn release(&self, root: &Path) {
        self.held.lock().unwrap().remove(root);
        if let Some(released) = &self.released {
            let _ = released.send(root.to_path_buf());
        }
    }
    fn stop(&self) {}
}

fn fake(first_none: bool) -> FakeBuilder {
    FakeBuilder { ensures: AtomicUsize::new(0), first_none, held: Mutex::new(HashSet::new()), entered: None, answer: None, released: None }
}

fn fixture(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let tmp = TempDir::new(tag);
    let root = tmp.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let db = ::store::location::database_path(&root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(db, b"index").unwrap();
    let state = tmp.join("state");
    std::fs::create_dir_all(&state).unwrap();
    ::builder::registry::pin_project(&state, &root).unwrap();
    (tmp, root, state)
}

fn start(state: &Path, builder: Arc<FakeBuilder>, idle: Option<Duration>) -> (Arc<Engine>, DaemonHousekeeping) {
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
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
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
    if builder.ensures.load(Ordering::SeqCst) < 2 {
        jobs.tick();
        jobs.pinned_pass();
    }
    assert!(builder.ensures.load(Ordering::SeqCst) >= 2);
    assert!(builder.held.lock().unwrap().contains(&root));
    assert!(engine.projects.roots().contains(&root));
    jobs.stop();
    engine.stop();
}

#[test]
fn stop_while_ensure_blocks_releases_a_late_hold() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (_tmp, root, state) = fixture("pinned-a4");
    let (entered, waiting) = mpsc::channel();
    let (answer, blocked) = mpsc::channel();
    let (released, release_received) = mpsc::channel();
    let builder =
        Arc::new(FakeBuilder { entered: Some(entered), answer: Some(Mutex::new(blocked)), released: Some(released), ..fake(false) });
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
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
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
