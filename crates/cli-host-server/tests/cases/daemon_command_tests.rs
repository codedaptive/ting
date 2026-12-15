use cli_host_server::daemon_command;
use ::cli_support_server::ServeEnv;
use ::cli_support_terminal::ASCII_GLYPHS;
use ::server_host_daemon::daemon::Daemon;
use ::server_host_proxy::daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

fn run(args: &[&str], env: &ServeEnv) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = daemon_command(&args, env, &ASCII_GLYPHS, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn env_for(state: &std::path::Path) -> ServeEnv {
    ServeEnv {
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    }
}

#[test]
fn shows_the_running_server_or_says_there_is_none() {
    let _measurements = crate::MEASUREMENTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let tmp = TempDir::new("daemon-cmd");
    let (code, out, _) = run(&[], &env_for(&tmp.join("missing")));
    assert_eq!(
        (code, out.as_str()),
        (0, "[i] No Ting server running.\n")
    );
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &tmp.path).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let daemon = Daemon::start(&paths, engine, "1.2.3", None).unwrap();
    let (code, out, _) = run(&[], &env_for(&tmp.path));
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0].starts_with(&format!("pid {}  v1.2.3  up ", std::process::id())),
        "{out}"
    );
    assert_eq!(
        lines[1],
        format!("socket: {}", daemon.socket_path.display())
    );
    assert_eq!(
        lines[2],
        format!("http: http://127.0.0.1:{}/mcp", daemon.http_port.unwrap())
    );
    assert_eq!(
        lines[3],
        format!("state dir: {}", paths.state_dir.display())
    );
    daemon.stop();
}

#[path = "daemon_http.rs"]
mod daemon_http;

#[test]
fn a_bad_state_dir_or_an_unknown_option_fails() {
    let (code, _, err) = run(&[], &env_for(std::path::Path::new("relative")));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("[ERR] Failed to reach the Ting server: "),
        "{err}"
    );
    let tmp = TempDir::new("daemon-cmd-opt");
    let (code, _, err) = run(&["--stopp"], &env_for(&tmp.path));
    assert_eq!(
        (code, err.as_str()),
        (1, "error: unknown option '--stopp'\n")
    );
}

#[test]
fn stop_with_no_server_says_so_and_a_holder_it_cannot_prove_is_left_running() {
    let tmp = TempDir::new("daemon-stop");
    let (code, out, _) = run(&["--stop"], &env_for(&tmp.path));
    assert_eq!(
        (code, out.as_str()),
        (0, "[i] No Ting server running.\n")
    );
    let paths = ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &tmp.path).unwrap();
    let lock = ::server_host_proxy::daemon::ServerLock {
        pid: std::process::id(),
        version: "1.0.0".into(),
        socket_path: tmp.join("nothing.sock").display().to_string(),
        started_at: 1,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let (code, _, err) = run(&["--stop"], &env_for(&tmp.path));
    assert_eq!(code, 1);
    assert_eq!(
        err,
        format!(
            "[ERR] Process {} holds the server lock but did not answer as the Ting server, so it was left \
             running. If it is not a Ting server, delete the stale server.pid in the state dir.\n",
            std::process::id()
        )
    );
}
