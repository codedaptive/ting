// codechi:test rit
mod integration {
    use super::super::{Daemon, ServerPaths};
    use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
    use crate::engine::Engine;
    use ::server_core::projects::{open_fake_project, OpenProjects};
    use ::server_core::protocol::ToolRegistry;
    use ::shared::test_repo::TempDir;
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::{mpsc, Arc, Mutex};
    use std::sync::atomic::{AtomicUsize, Ordering};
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
            if let Some(entered) = &self.entered { let _ = entered.send(()); }
            if let Some(answer) = &self.answer { answer.lock().unwrap().recv().unwrap(); }
            if self.first_none && call == 0 {
                return ProjectEnsureOutcome::None { worktree: None, unbuilt: None };
            }
            self.held.lock().unwrap().insert(root.to_path_buf());
            ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
        }
        fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
            self.held.lock().unwrap().contains(root).then(|| ::builder::BuilderFreshness {
                root: root.to_string_lossy().into_owned(), watching: true, caught_up: true, degraded_reason: None,
                recovering: false, pending_files: vec![],
            })
        }
        fn release(&self, root: &Path) {
            self.held.lock().unwrap().remove(root);
            if let Some(released) = &self.released { let _ = released.send(root.to_path_buf()); }
        }
        fn stop(&self) {}
    }

    fn fake(first_none: bool) -> FakeBuilder {
        FakeBuilder {
            ensures: AtomicUsize::new(0), first_none, held: Mutex::new(HashSet::new()),
            entered: None, answer: None, released: None,
        }
    }

    fn fixture(tag: &str) -> (TempDir, PathBuf, ServerPaths) {
        let tmp = TempDir::new(tag);
        let root = tmp.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let db = ::store::location::database_path(&root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, b"index").unwrap();
        let state = tmp.join("state");
        std::fs::create_dir_all(&state).unwrap();
        ::builder::registry::pin_project(&state, &root).unwrap();
        let paths = ServerPaths::for_state_dir(&state).unwrap();
        (tmp, root, paths)
    }

    fn start(paths: &ServerPaths, builder: Arc<FakeBuilder>, idle: Option<Duration>) -> Daemon {
        let hook = builder.clone();
        let projects = OpenProjects::new(open_fake_project(), idle)
            .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| hook.release(root)));
        let engine = Engine::new(ToolRegistry::new(), projects).with_builder(builder);
        Daemon::start(paths, engine, "1", None).unwrap()
    }

    #[test]
    fn rit_open_without_a_hold_is_retried_on_the_next_pass() {
        let (_tmp, root, paths) = fixture("pinned-a1");
        let builder = Arc::new(fake(true));
        let daemon = start(&paths, builder.clone(), None);
        while !daemon.engine.projects.roots().contains(&root) { std::thread::yield_now(); }
        assert!(!builder.held.lock().unwrap().contains(&root));
        // The tick's opener pass is not waited for; `pinned_pass` waits for it, or runs the pass itself when the
        // tick's has not begun. Both can instead join the startup pass if it is still finishing; it has surely
        // ended by the second round.
        daemon.housekeeping_tick();
        daemon.pinned_pass();
        if builder.ensures.load(Ordering::SeqCst) < 2 {
            daemon.housekeeping_tick();
            daemon.pinned_pass();
        }
        assert!(builder.ensures.load(Ordering::SeqCst) >= 2);
        assert!(builder.held.lock().unwrap().contains(&root));
        assert!(daemon.engine.projects.roots().contains(&root));
        daemon.stop();
    }

    #[test]
    fn rit_stop_while_ensure_blocks_releases_a_late_hold() {
        let (_tmp, root, paths) = fixture("pinned-a4");
        let (entered, waiting) = mpsc::channel();
        let (answer, blocked) = mpsc::channel();
        let (released, release_received) = mpsc::channel();
        let builder = Arc::new(FakeBuilder {
            entered: Some(entered), answer: Some(Mutex::new(blocked)), released: Some(released), ..fake(false)
        });
        let daemon = start(&paths, builder.clone(), None);
        waiting.recv().unwrap();
        assert!(!daemon.engine.projects.roots().contains(&root));
        daemon.stop();
        answer.send(()).unwrap();
        assert_eq!(release_received.recv().unwrap(), root);
        assert!(!daemon.engine.projects.roots().contains(&root));
        assert!(!builder.held.lock().unwrap().contains(&root));
        daemon.pinned_pass();
        assert!(!daemon.engine.projects.roots().contains(&root));
    }

    #[test]
    fn rit_idle_close_keeps_registry_pin_and_closes_unpinned_peer() {
        let (tmp, root, paths) = fixture("pinned-idle");
        let builder = Arc::new(fake(false));
        let idle = Duration::from_secs(1);
        let daemon = start(&paths, builder, Some(idle));
        daemon.pinned_pass();
        let peer = tmp.join("peer");
        std::fs::create_dir_all(&peer).unwrap();
        daemon.engine.projects.open(&peer).unwrap();
        daemon.engine.projects.close_idle(Instant::now() + idle);
        assert_eq!(daemon.engine.projects.roots(), vec![root]);
        daemon.stop();
    }
}
