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
    let engine = serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), ToolRegistry::new(), Some(Duration::from_secs(7)), None, &tmp.path.join("state"));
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
    let engine = serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), ToolRegistry::new(), None, Some(recording.clone()), &tmp.path.join("state"));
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
    use super::super::serve_engine::serve_engine;
    use ::builder::registry::{pin_project, register_project, RegisterOptions};
    use ::index::{build_project_index, IndexOptions};
    use ::server_core::protocol::ToolRegistry;
    use ::shared::test_repo::TempDir;
    use ::store::location::database_path;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    #[test]
    fn index_reader_does_not_open_during_release_fence() {
        let root = TempDir::new("serve-engine-reader-fence");
        let state = TempDir::new("serve-engine-reader-state");
        let engine = serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), ToolRegistry::new(), None, None, &state.path);
        assert!(matches!(engine.projects.open_index_reader_in(&root.path, None, |_| ()), Some(Err(_))));
        let fenced = engine.projects.release_fenced_in(&root.path, None, || {
            engine.projects.open_index_reader_in(&root.path, None, |_| ())
        });
        assert!(fenced.is_none());
    }

    fn indexed(root: &Path) -> PathBuf {
        std::fs::write(root.join("main.ts"), "export function main() { return 1; }\n").unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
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
        let engine = serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), ToolRegistry::new(), Some(idle), None, &state.path);
        drop(engine.projects.open(&pinned.path).unwrap());
        drop(engine.projects.open(&peer.path).unwrap());
        assert_eq!(engine.projects.close_idle(Instant::now() + idle), [peer_root]);
        assert_eq!(engine.projects.roots(), [pinned_root]);
    }
}
