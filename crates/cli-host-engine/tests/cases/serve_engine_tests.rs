use tool_protocol::Projects;
use cli_host_engine::serve_engine;
use ::server_host::builder::test_builder::RecordingBuilder;
use ::server_core_tools::protocol::ToolRegistry;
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

// The pin check reads the real registry (`builder::registry`) and the table opens real indexes, so these run on
// indexed roots in temp folders (the rit_ tests).
mod integration {
    use tool_protocol::Projects;
    use super::DATABASE_OPEN_ERROR;
    use cli_host_engine::serve_engine;
    use ::builder::registry::{layer_path, pin_project, register_project, ProjectLayer, RegisterOptions};
    use index_data::ProjectKind;
    use ::index::{build_project_index, IndexOptions};
    use ::server_core_tools::protocol::ToolRegistry;
    use ::shared::test_repo::TempDir;
    use ::store::location::{database_path, database_path_in};
    use ::store::{LayeredStore, Store, StoreBatch};
    use ::tool_support::project::with_indexed_project;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// `root` with one source file, indexed; returned by its canonical path, the spelling the table keys roots by.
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

    /// The data folder a request names in the layered rows.
    const NAME: &str = ".ccting-x";

    /// `top` registered over `base` in `state` by a hand-written layer record (the record `project_layer_of` reads),
    /// with `base` indexed in `base_folder` and `top`'s overlay in `NAME` stacked over that index.
    fn layered(state: &Path, top: &Path, base: &Path, base_folder: Option<&str>) {
        let canonical = |root: &Path| std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned();
        let record = ProjectLayer { root: canonical(top), kind: ProjectKind::Overlay, base: canonical(base) };
        let path = layer_path(state, &record.root);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, serde_json::to_string(&record).unwrap()).unwrap();
        let store = Store::open_writer(&database_path_in(base, base_folder)).unwrap();
        store.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        store.close().unwrap();
        let reader = Store::open_reader(&database_path_in(base, base_folder)).unwrap();
        let overlay = LayeredStore::create(&database_path_in(top, Some(NAME)), Box::new(reader)).unwrap();
        overlay.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
    }

    // Spec rule 39: in a named data folder the name applies to every layer's root, bases included.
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
