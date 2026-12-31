// codechi:test zit
mod integration {
    use super::super::{Daemon, ServerPaths};
    use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
    use crate::engine::Engine;
    use crate::protocol::Session;
    use ::server_core::anchor::resolve_repo_anchor;
    use ::server_core::projects::{open_fake_project, OpenProjects};
    use ::server_core::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};
    use ::shared::test_repo::TempDir;
    use serde_json::{json, Value};
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::Duration;

    struct FakeBuilder {
        ensures: AtomicUsize,
        always_building: bool,
        held: Mutex<HashSet<PathBuf>>,
        entered: mpsc::Sender<()>,
    }

    impl ProjectBuilder for FakeBuilder {
        fn ensure(&self, root: &Path, _: &Path) -> ProjectEnsureOutcome {
            let call = self.ensures.fetch_add(1, Ordering::SeqCst);
            if call == 0 {
                self.entered.send(()).unwrap();
            }
            if call == 0 || self.always_building {
                return ProjectEnsureOutcome::Building { root: root.to_path_buf() };
            }
            self.held.lock().unwrap().insert(root.to_path_buf());
            ProjectEnsureOutcome::Ready { root: root.to_path_buf() }
        }

        fn freshness(&self, root: &Path) -> Option<::builder::BuilderFreshness> {
            self.held.lock().unwrap().contains(root).then(|| ::builder::BuilderFreshness {
                root: root.to_string_lossy().into_owned(),
                watching: true,
                caught_up: true,
                degraded_reason: None,
                recovering: false,
                pending_files: vec![],
            })
        }

        fn release(&self, root: &Path) {
            self.held.lock().unwrap().remove(root);
        }

        fn stop(&self) {}
    }

    struct OpenTool;

    impl Tool for OpenTool {
        fn name(&self) -> &str { "explore" }

        fn definition(&self) -> Value {
            json!({"name": "explore", "inputSchema": {"type": "object"}})
        }

        fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
            drop(call.projects.open(&call.project_path)?);
            Ok(ToolResult::text("opened"))
        }
    }

    fn fixture(always_building: bool) -> (TempDir, PathBuf, Arc<FakeBuilder>, Daemon) {
        let tmp = TempDir::new("pinned-failed-open");
        let root = tmp.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let db = ::store::location::database_path(&root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        ::store::Store::open_writer(&db).unwrap().close().unwrap();
        let state = tmp.join("state");
        std::fs::create_dir_all(&state).unwrap();
        ::builder::registry::pin_project(&state, &root).unwrap();
        let paths = ServerPaths::for_state_dir(&state).unwrap();
        let (entered, waiting) = mpsc::channel();
        let builder = Arc::new(FakeBuilder {
            ensures: AtomicUsize::new(0),
            always_building,
            held: Mutex::new(HashSet::new()),
            entered,
        });
        let hook = builder.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_release_hook_in(Arc::new(move |root: &Path, _| hook.release(root)));
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(OpenTool));
        let engine = Engine::new(registry, projects).with_builder(builder.clone());
        let daemon = Daemon::start(&paths, engine, "1", None).unwrap();
        waiting.recv_timeout(Duration::from_secs(10)).unwrap();
        daemon.pinned_pass();
        (tmp, root, builder, daemon)
    }

    fn record_finished_build(root: &Path) {
        ::store::Store::open_writer(&::store::location::database_path(root))
            .unwrap()
            .finish_index_job(&Default::default(), &[("fixture", "value")], 1)
            .unwrap();
    }

    #[test]
    fn zit_a_failed_pinned_open_is_not_reopened_by_the_pass_but_a_callers_request_opens_it() {
        let (_tmp, root, builder, daemon) = fixture(false);
        daemon.pinned_pass();
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 1);
        assert!(!daemon.engine.projects.roots().contains(&root));
        for _ in 0..3 {
            daemon.housekeeping_tick();
            daemon.pinned_pass();
            assert_eq!(builder.ensures.load(Ordering::SeqCst), 1);
            assert!(!daemon.engine.projects.roots().contains(&root));
        }

        let session = Session::shared(Some(resolve_repo_anchor(&root)), &[], daemon.engine.clone());
        let request = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": "explore", "arguments": {"projectPath": root}}
        });
        let reply: Value = serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
        assert_eq!(reply["result"]["content"][0]["text"], "opened", "{reply}");
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
        assert!(daemon.engine.projects.roots().contains(&root));
        assert!(builder.freshness(&root).is_some());
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
        daemon.stop();
    }

    #[test]
    fn zit_a_finished_build_reopens_a_failed_pinned_root_once_and_opens_it_again_after_a_close() {
        let (_tmp, root, builder, daemon) = fixture(false);
        daemon.pinned_pass();
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 1);
        assert!(!daemon.engine.projects.roots().contains(&root));

        builder.held.lock().unwrap().insert(root.clone());
        record_finished_build(&root);
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
        assert!(daemon.engine.projects.roots().contains(&root));
        for _ in 0..3 {
            daemon.housekeeping_tick();
            daemon.pinned_pass();
            assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
            assert!(daemon.engine.projects.roots().contains(&root));
        }

        assert!(daemon.engine.projects.release(&root));
        assert!(builder.freshness(&root).is_none());
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 3);
        assert!(daemon.engine.projects.roots().contains(&root));
        daemon.stop();
    }

    #[test]
    fn zit_a_failed_reopen_after_a_finished_build_is_not_retried() {
        let (_tmp, root, builder, daemon) = fixture(true);
        daemon.pinned_pass();
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 1);
        assert!(!daemon.engine.projects.roots().contains(&root));

        builder.held.lock().unwrap().insert(root.clone());
        record_finished_build(&root);
        daemon.pinned_pass();
        assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
        assert!(!daemon.engine.projects.roots().contains(&root));
        assert!(builder.freshness(&root).is_some());
        for _ in 0..3 {
            daemon.housekeeping_tick();
            daemon.pinned_pass();
            assert_eq!(builder.ensures.load(Ordering::SeqCst), 2);
            assert!(!daemon.engine.projects.roots().contains(&root));
            assert!(builder.freshness(&root).is_some());
        }
        daemon.stop();
    }
}
