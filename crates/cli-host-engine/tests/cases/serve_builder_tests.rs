use cli_host_engine::serve_builder;
use ::cli_support_server::ServeEnv;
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

mod integration {
    #[test]
    fn zit_the_engine_releases_each_row_in_its_own_folder() {
        let tmp = ::shared::test_support::TempDir::new("serve-engine-release-in");
        let root = std::fs::canonicalize(&tmp.path).unwrap();
        for folder in [None, Some(".ccting-x")] {
            let recorder = std::sync::Arc::new(server_builder_fake::RecordingBuilder::default());
            let engine = cli_host_engine::serve_engine(
                ::server_core_tools::protocol::ToolRegistry::new(),
                None,
                Some(recorder.clone()),
                &tmp.path.join("state"),
            );
            engine.projects.release_in(&tmp.path, folder);
            assert_eq!(*recorder.asked_in.lock().unwrap(), [("release_in", root.clone(), folder.map(str::to_owned))]);
        }
    }
}
