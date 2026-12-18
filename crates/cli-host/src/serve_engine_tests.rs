// codechi:test rit
use super::serve_engine::serve_engine;
use ::server_host::builder::test_builder::RecordingBuilder;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::Duration;

/// The start of tool-support's `database_open_error` text.
const DATABASE_OPEN_ERROR: &str = "Could not open the Ting database at ";

#[test]
fn rit_opens_projects_from_their_index_and_without_a_builder_has_none() {
    let tmp = TempDir::new("serve-engine-plain");
    let engine = serve_engine(ToolRegistry::new(), Some(Duration::from_secs(7)), None, &tmp.path.join("state"));
    assert!(engine.builder.is_none());
    assert_eq!(engine.projects.idle_timeout(), Some(Duration::from_secs(7)));
    let Err(refused) = engine.projects.open(&tmp.path) else {
        panic!("a directory with no index opened");
    };
    assert!(refused.starts_with(DATABASE_OPEN_ERROR), "{refused}");
    let Err(refused_in) = engine.projects.open_in(&tmp.path, Some(".ccting-x")) else {
        panic!("a directory with no index in .ccting-x opened");
    };
    assert!(
        refused_in.starts_with(DATABASE_OPEN_ERROR) && refused_in.contains(".ccting-x"),
        "{refused_in}"
    );
}

#[test]
fn with_a_builder_the_engine_asks_it_and_the_table_releases_through_it() {
    let tmp = TempDir::new("serve-engine-builder");
    let recording = Arc::new(RecordingBuilder::default());
    let engine = serve_engine(ToolRegistry::new(), None, Some(recording.clone()), &tmp.path.join("state"));
    let builder = engine.builder.as_ref().expect("the engine's builder");
    builder.ensure(&tmp.path, &tmp.path);
    engine.projects.release(&tmp.path);
    let path = tmp.path.display();
    assert_eq!(
        recording.asked(),
        [format!("ensure {path} {path}"), format!("release {path}")]
    );
}

mod integration {
    use super::DATABASE_OPEN_ERROR;
    use super::super::serve_engine::serve_engine;
    use ::builder::registry::{layer_path, pin_project, register_project, ProjectKind, ProjectLayer, RegisterOptions};
    use ::index::{build_project_index, IndexOptions};
    use ::server_core::protocol::ToolRegistry;
    use ::server_host::builder::{ProjectBuilder, ProjectEnsureOutcome, WatchSyncError};
    use ::shared::test_repo::TempDir;
    use ::store::location::{database_path, database_path_in};
    use ::store::{LayeredStore, Store, StoreBatch};
    use ::tool_support::project::with_indexed_project;
    use std::path::{Path, PathBuf};
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    fn indexed(root: &Path) -> PathBuf {
        std::fs::write(root.join("main.ts"), "export function main() { return 1; }\n").unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        let built = build_project_index(root, &database_path(root), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        std::fs::canonicalize(root).unwrap()
    }

    #[test]
    fn rit_a_pinned_root_survives_the_idle_close_and_an_unpinned_peer_does_not() {
        let pinned = TempDir::new("serve-engine-pinned");
        let peer = TempDir::new("serve-engine-peer");
        let state = TempDir::new("serve-engine-state");
        let pinned_root = indexed(&pinned.path);
        let peer_root = indexed(&peer.path);
        register_project(&state.path, &pinned_root, &RegisterOptions::default()).unwrap();
        pin_project(&state.path, &pinned_root).unwrap();
        let idle = Duration::from_secs(60);
        let engine = serve_engine(ToolRegistry::new(), Some(idle), None, &state.path);
        drop(engine.projects.open(&pinned.path).unwrap());
        drop(engine.projects.open(&peer.path).unwrap());
        assert_eq!(engine.projects.close_idle(Instant::now() + idle), [peer_root]);
        assert_eq!(engine.projects.roots(), [pinned_root]);
    }

    const NAME: &str = ".ccting-x";

    fn register_overlay(state: &Path, top: &Path, base: &Path) {
        let canonical = |root: &Path| std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned();
        let record = ProjectLayer { root: canonical(top), kind: ProjectKind::Overlay, base: canonical(base) };
        let path = layer_path(state, &record.root);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_string(&record).unwrap()).unwrap();
    }

    struct BlockingBuilder {
        wait: Mutex<mpsc::Receiver<()>>,
        starts: Mutex<Vec<(PathBuf, Option<String>)>>,
    }

    impl ProjectBuilder for BlockingBuilder {
        fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
            let _ = self.wait.lock().unwrap().recv();
            ProjectEnsureOutcome::default()
        }

        fn catch_up_start(&self, root: &Path, folder: Option<&str>) -> Option<Result<(), WatchSyncError>> {
            self.starts.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_owned)));
            Some(Ok(()))
        }

        fn release(&self, _: &Path) {}

        fn stop(&self) {}
    }

    #[test]
    fn rit_open_starts_stale_overlay_catch_up_without_waiting_for_the_builder() {
        let state = TempDir::new("serve-engine-state");
        let top = TempDir::new("serve-engine-top");
        let base = TempDir::new("serve-engine-base");
        let root = std::fs::canonicalize(&top.path).unwrap();
        register_overlay(&state.path, &root, &indexed(&base.path));
        let (_release, wait) = mpsc::channel();
        let builder = Arc::new(BlockingBuilder {
            wait: Mutex::new(wait),
            starts: Mutex::default(),
        });
        let engine = serve_engine(ToolRegistry::new(), None, Some(builder.clone()), &state.path);
        let (done, opened) = mpsc::channel();
        let path = root.clone();
        let opener = std::thread::spawn(move || {
            let _ = engine.projects.open(&path);
            let _ = done.send(());
        });
        opened.recv_timeout(Duration::from_secs(10)).expect("open blocked on the builder");
        opener.join().unwrap();
        assert_eq!(*builder.starts.lock().unwrap(), [(root, None)]);
    }

    fn layered(state: &Path, top: &Path, base: &Path, base_folder: Option<&str>) {
        register_overlay(state, top, base);
        let store = Store::open_writer(&database_path_in(base, base_folder)).unwrap();
        store.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        store.close().unwrap();
        let reader = Store::open_reader(&database_path_in(base, base_folder)).unwrap();
        let overlay = LayeredStore::create(&database_path_in(top, Some(NAME)), Box::new(reader)).unwrap();
        overlay.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    }

    #[test]
    fn rit_open_in_a_named_folder_opens_over_the_base_stack_in_that_folder() {
        for (base_folder, opens) in [(Some(NAME), true), (None, false)] {
            let tmp = TempDir::new("serve-engine-layered");
            let (state, top, base) = (tmp.path.join("state"), tmp.path.join("top"), tmp.path.join("base"));
            std::fs::create_dir(&top).unwrap();
            std::fs::create_dir(&base).unwrap();
            layered(&state, &top, &base, base_folder);
            let engine = serve_engine(ToolRegistry::new(), None, None, &state);
            match engine.projects.open_in(&top, Some(NAME)) {
                Ok(handle) => {
                    assert!(opens, "{base_folder:?}: opened with the base indexed only in the default folder");
                    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.has_base()), Some(true), "{base_folder:?}");
                }
                Err(refused) => {
                    assert!(!opens, "{base_folder:?}: {refused}");
                    assert!(refused.starts_with(DATABASE_OPEN_ERROR), "{refused}");
                    assert!(refused.contains(&database_path_in(&std::fs::canonicalize(&base).unwrap(), Some(NAME)).display().to_string()), "{refused}");
                }
            }
        }
    }
}
