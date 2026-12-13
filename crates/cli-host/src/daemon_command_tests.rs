use super::daemon_command;
use ::cli_support::ServeEnv;
use ::cli_support::ASCII_GLYPHS;
use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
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

#[test]
fn zut_help_option_prints_help_and_exits_0() {
    let env = env_for(std::path::Path::new("relative"));
    let help = format!(
        "Usage: {} daemon|daemons [options]\n\n\
        Show the running Ting MCP server (one per machine) and optionally stop it\n\n\
        Options:\n\
        \x20 --stop      Stop the running Ting server\n\
        \x20 -h, --help  display help for command\n",
        shared::PROGRAM_NAME
    );
    let error = "error: too many arguments for 'daemon'. Expected 0 arguments but got 1.\n";
    for (args, expected) in [
        (&["-h"][..], (0, help.as_str(), "")),
        (&["--help"], (0, help.as_str(), "")),
        (&["--bogus", "--help"], (0, help.as_str(), "")),
        (&["--stop", "--help"], (0, help.as_str(), "")),
        (&["extra", "-h"], (0, help.as_str(), "")),
        (&["--", "-h"], (1, "", error)),
    ] {
        let (code, out, err) = run(args, &env);
        assert_eq!((code, out.as_str(), err.as_str()), expected, "args {args:?}");
    }
}

#[test]
fn ansi_no_server_colors_info_in_status_and_stop() {
    let tmp = TempDir::new("daemon-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    for args in [vec![], vec!["--stop".to_string()]] {
        let mut out = Vec::new();
        assert_eq!(daemon_command(&args, &env_for(&tmp.join("missing")), &g, &mut out, &mut Vec::new()), 0);
        assert_eq!(String::from_utf8(out).unwrap(), "\x1b[34mℹ\x1b[0m No Ting server running.\n");
    }
}

#[test]
fn ansi_bad_state_dir_colors_error_glyph() {
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(daemon_command(&[], &env_for(std::path::Path::new("relative")), &g, &mut Vec::new(), &mut err), 1);
    assert!(String::from_utf8(err).unwrap().starts_with("\x1b[31m✗\x1b[0m Failed to reach the Ting server: "));
}

fn env_for(state: &std::path::Path) -> ServeEnv {
    ServeEnv {
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    }
}

#[test]
fn shows_the_running_server_or_says_there_is_none() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-cmd");
    let (code, out, _) = run(&[], &env_for(&tmp.join("missing")));
    assert_eq!(
        (code, out.as_str()),
        (0, "[i] No Ting server running.\n")
    );
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, &tmp.path).unwrap();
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

mod integration {
    use super::{env_for, run};
    use ::server_core::projects::open_fake_project;
    use ::server_core::projects::OpenProjects;
    use ::server_core::protocol::ToolRegistry;
    use ::server_host::daemon::Daemon;
    use ::server_host::daemon::ServerPaths;
    use ::server_host::engine::Engine;
    use ::server_host::http::{read_http_request, write_http_response, HttpResponse};
    use ::shared::test_repo::TempDir;
    use std::io::BufReader;
    use std::net::{TcpListener, TcpStream};

    /// A port on 127.0.0.1 whose one connection `answer` takes, on a thread joined by the returned handle.
    fn answered_port(answer: fn(TcpStream)) -> (u16, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        (port, std::thread::spawn(move || answer(listener.accept().unwrap().0)))
    }

    fn answer_with_pid(stream: TcpStream, pid: u32) {
        // A hang guard, not a timing budget.
        stream.set_read_timeout(Some(std::time::Duration::from_secs(60))).unwrap();
        read_http_request(&mut BufReader::new(stream.try_clone().unwrap())).unwrap();
        let response = HttpResponse {
            status: 405,
            headers: vec![("Ccting-Server-Pid".into(), pid.to_string())],
            body: Vec::new(),
        };
        write_http_response(&mut &stream, &response).unwrap();
    }

    #[test]
    fn zit_the_http_line_says_who_serves_the_recorded_port() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("daemon-cmd-http");
        let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, &tmp.path).unwrap();
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
        let daemon = Daemon::start(&paths, engine, "1.2.3", None).unwrap();
        let free = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let (closer, closed) = answered_port(drop);
        let (impostor, answered) = answered_port(|s| answer_with_pid(s, std::process::id() + 1));
        let silent_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let silent = silent_listener.local_addr().unwrap().port();
        let held = |port: u16| format!("http: port {port} is held by another program; sessions use the socket");
        let rows = [
            ("no record", None, None, "http: no port recorded".to_string()),
            ("nothing listens", Some(free), None, format!("http: not listening on port {free}")),
            ("closes without answering", Some(closer), Some(closed), held(closer)),
            ("another server's pid", Some(impostor), Some(answered), held(impostor)),
            ("never answers", Some(silent), None, held(silent)),
        ];
        for (case, port, answering, expected) in rows {
            let _ = std::fs::remove_file(&paths.http_port_file);
            if let Some(port) = port {
                std::fs::write(&paths.http_port_file, port.to_string()).unwrap();
            }
            let (code, out, _) = run(&[], &env_for(&tmp.path));
            assert_eq!(code, 0, "{case}");
            assert_eq!(out.lines().nth(2), Some(expected.as_str()), "{case}: {out}");
            if let Some(thread) = answering {
                thread.join().unwrap();
            }
        }
        daemon.stop();
    }
}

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
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, &tmp.path).unwrap();
    let lock = ::server_host::daemon::ServerLock {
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
