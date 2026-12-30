// codechi:test rit
use super::serve_builder::serve_builder;
use ::cli_support::ServeEnv;
use std::path::PathBuf;

#[test]
fn no_program_or_a_state_dir_it_cannot_name_gives_no_builder() {
    assert!(serve_builder(&ServeEnv::default()).is_none());
    let relative = ServeEnv {
        builder_program: Some(PathBuf::from("/bin/ccting")),
        state_dir: Some("relative".into()),
        ..ServeEnv::default()
    };
    assert!(serve_builder(&relative).is_none());
}

#[test]
fn a_program_and_a_state_dir_give_a_builder_that_has_not_started() {
    let env = ServeEnv {
        builder_program: Some(PathBuf::from("/nonexistent/ccting")),
        state_dir: Some("/state".into()),
        ..ServeEnv::default()
    };
    let builder = serve_builder(&env).expect("a builder");
    // Nothing has started it (only an ensure does, `BuilderOnDemand`), so these return at once.
    builder.release(std::path::Path::new("/r"));
    builder.stop();
}

/// Records each `release_in` the engine's table hook asks, as "root folder-key".
#[derive(Default)]
struct ReleaseRecorder(std::sync::Mutex<Vec<String>>);

impl ::server_host::builder::ProjectBuilder for ReleaseRecorder {
    fn ensure(&self, _: &std::path::Path, _: &std::path::Path) -> ::server_host::builder::ProjectEnsureOutcome {
        ::server_host::builder::ProjectEnsureOutcome::default()
    }
    fn release(&self, root: &std::path::Path) {
        self.0.lock().unwrap().push(format!("release {}", root.display()));
    }
    fn release_in(&self, root: &std::path::Path, folder: Option<&str>) {
        self.0.lock().unwrap().push(format!("release_in {} {folder:?}", root.display()));
    }
    fn stop(&self) {}
}

mod integration {
    use super::*;

    #[test]
    fn zit_the_engine_releases_each_row_in_its_own_folder() {
        let tmp = ::shared::test_repo::TempDir::new("serve-engine-release-in");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        for (folder, asked) in [
            (None, format!("release_in {} None", root.display())),
            (Some(".ccting-x"), format!("release_in {} Some(\".ccting-x\")", root.display())),
        ] {
            let recorder = std::sync::Arc::new(ReleaseRecorder::default());
            let engine = super::super::serve_engine::serve_engine(::std::sync::Arc::new(::source_files::DiskFileSource), 
                ::server_core::protocol::ToolRegistry::new(),
                None,
                Some(recorder.clone()),
                &tmp.path.join("state"),
            );
            engine.projects.release_in(&tmp.path, folder);
            assert_eq!(*recorder.0.lock().unwrap(), [asked], "{folder:?}");
        }
    }
}
