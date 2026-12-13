use cli_host_server::run_server_process;
use ::cli_support::ServeEnv;
use ::cli_support::ServeMode;
use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;

// The serving path blocks until a signal, so it is run through the binary (tests/validation/server); these are its exits.

#[test]
fn a_state_dir_it_cannot_name_exits_one() {
    let env = ServeEnv {
        mode: ServeMode::Server,
        state_dir: Some("relative".into()),
        ..ServeEnv::default()
    };
    let mut errors = Vec::new();
    assert_eq!(
        run_server_process(ToolRegistry::new(), &env, &mut errors),
        1
    );
    assert!(String::from_utf8(errors)
        .unwrap()
        .contains("must be an absolute path"));
}

#[test]
fn a_lock_another_server_holds_exits_zero() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let state = std::env::temp_dir().join(format!("ccting-rsp-{}", std::process::id()));
    std::fs::create_dir_all(&state).unwrap();
    let state = std::fs::canonicalize(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, &state).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let holder = Daemon::start(&paths, engine, "x", None).unwrap();
    let env = ServeEnv {
        mode: ServeMode::Server,
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    };
    let mut errors = Vec::new();
    assert_eq!(
        run_server_process(ToolRegistry::new(), &env, &mut errors),
        0
    );
    let errors = String::from_utf8(errors).unwrap();
    assert!(
        errors.contains(&format!(
            "Another server (pid {}) already holds the lock; exiting.",
            std::process::id()
        )),
        "{errors}"
    );
    holder.stop();
    let _ = std::fs::remove_dir_all(&state);
}
