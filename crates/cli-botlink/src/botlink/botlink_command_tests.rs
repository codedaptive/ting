// codechi:test rit
use super::botlink_command;
use super::test_daemon::start;
use ::cli_support::ServeEnv;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::io::Cursor;
use std::path::Path;

/// Runs the command in `env` with `args` and `stdin`; the exit code and stdout, which must be one JSON line or
/// empty.
fn bot(env: &ServeEnv, args: &[&str], launch_dir: Option<&Path>, stdin: &str) -> (i32, Option<Value>) {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let mut out = Vec::new();
    let mut input = Cursor::new(stdin.as_bytes().to_vec());
    let code = botlink_command(&args, env, launch_dir, &mut input, &mut out);
    let text = String::from_utf8(out).unwrap();
    if text.is_empty() {
        return (code, None);
    }
    assert_eq!(text.matches('\n').count(), 1, "{text}");
    (code, Some(serde_json::from_str(text.trim_end()).unwrap()))
}

#[test]
fn usage_errors_exit_64_with_ok_false() {
    let (code, out) = bot(&ServeEnv::default(), &["fetch"], None, "");
    assert_eq!(code, 64);
    let out = out.unwrap();
    assert_eq!(out["ok"], json!(false));
    assert!(out["error"]
        .as_str()
        .unwrap()
        .contains("unknown botlink operation"));
    let (code, out) = bot(&ServeEnv::default(), &["rpc", "[1]"], None, "");
    assert_eq!(code, 64);
    assert_eq!(
        out.unwrap()["error"],
        json!("the rpc frame is not a JSON object")
    );
}

#[test]
fn no_working_directory_or_no_server_exits_1() {
    let (code, out) = bot(&ServeEnv::default(), &["ping"], None, "");
    assert_eq!(
        (code, out.unwrap()["error"].clone()),
        (1, json!("cannot read the working directory"))
    );
    let tmp = TempDir::new("bot-cmd-none");
    let socket = tmp.path.join("nothing.sock");
    let (code, out) = bot(
        &ServeEnv::default(),
        &["ping", "--socket", socket.to_str().unwrap()],
        Some(&tmp.path),
        "",
    );
    assert_eq!(code, 1);
    assert_eq!(out.unwrap()["ok"], json!(false));
}

mod integration {
    use super::*;

    #[test]
    fn the_operations_against_a_server() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("bot-cmd-ops");
        let repo = init_repo(&tmp.path.join("repo"));
        let daemon = start(&tmp.path.join("state"), env!("CARGO_PKG_VERSION"));
        let socket = daemon.socket_path.to_str().unwrap().to_string();
        let run = |args: &[&str], stdin: &str| {
            let mut all = args.to_vec();
            all.extend(["--socket", socket.as_str()]);
            bot(&ServeEnv::default(), &all, Some(&repo), stdin)
        };

        let (code, out) = run(&["ping"], "");
        assert_eq!(code, 0);
        assert_eq!(
            out.unwrap(),
            json!({"ok": true, "transport": "socket", "endpoint": socket, "toolCount": 1, "build": env!("CARGO_PKG_VERSION")})
        );

        let (code, out) = run(&["list"], "");
        assert_eq!(code, 0);
        assert_eq!(out.unwrap()["tools"][0]["name"], json!("explore"));

        let (code, out) = run(
            &[
                "call",
                "explore",
                r#"{"projectPath":"src","depth":{"n":1}}"#,
            ],
            "",
        );
        assert_eq!(code, 0);
        let text = out.unwrap()["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string();
        let echoed: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(echoed["projectPath"], json!(repo.join("src")));
        assert_eq!(echoed["args"]["depth"], json!({"n": 1}));

        let (code, out) = run(&["call", "explore"], "");
        assert_eq!(code, 0);
        assert_eq!(
            out.unwrap(),
            json!({"content": [{"type": "text", "text": MISSING_PROJECT_PATH_TEXT}]})
        );

        let (code, out) = run(
            &["call", "node", "--projectPath", repo.to_str().unwrap()],
            "",
        );
        assert_eq!((code, out.unwrap()["isError"].clone()), (2, json!(true)));

        let (code, out) = run(&["call", "nope", "--projectPath", "."], "");
        assert_eq!(code, 1);
        assert!(out.unwrap()["error"]
            .as_str()
            .unwrap()
            .contains("Unknown tool: nope"));

        let (code, out) = run(&["rpc", r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#], "");
        assert_eq!(
            (code, out),
            (0, Some(json!({"jsonrpc": "2.0", "id": 7, "result": {}})))
        );

        let (code, out) = run(
            &["rpc"],
            "{\n\"jsonrpc\": \"2.0\", \"id\": \"s\", \"method\": \"tools/list\"\n}\n",
        );
        assert_eq!(code, 0);
        assert_eq!(out.unwrap()["id"], json!("s"));

        let (code, out) = run(
            &[
                "rpc",
                r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            ],
            "",
        );
        assert_eq!((code, out), (0, None));

        let (code, out) = run(
            &["rpc", r#"{"jsonrpc":"2.0","id":8,"method":"no/such"}"#],
            "",
        );
        assert_eq!(code, 1);
        assert_eq!(out.unwrap()["error"]["code"], json!(-32601));
        daemon.stop();
    }

    // The state dir's server is of a newer version, so botlink neither uses nor replaces it, and starts nothing.
    #[test]
    fn zit_a_ping_with_no_address_reports_why_the_server_cannot_be_reached() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("bot-cmd-newer");
        let state = tmp.path.join("state");
        let daemon = start(&state, "999999.0.0");
        let env = ServeEnv {
            state_dir: Some(state.display().to_string()),
            ..ServeEnv::default()
        };
        let error = format!(
            "cannot reach or start the Ting server: a server of version 999999.0.0 answers on {}, and this is \
             version {}.",
            daemon.socket_path.display(),
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(
            bot(&env, &["ping"], Some(&tmp.path), ""),
            (1, Some(json!({"ok": false, "error": error})))
        );
        daemon.stop();
    }

    #[test]
    fn a_non_local_address_exits_64_and_nothing_connects() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let port = listener.local_addr().unwrap().port();
        let (https, v6) = (format!("https://127.0.0.1:{port}"), format!("http://[::1]:{port}/mcp"));
        for (args, part) in [
            (&["ping", "--socket", url.as_str()][..], "local Unix socket"),
            (&["list", "--http", https.as_str()], "botlink talks only to the Ting server on this machine"),
            (&["ping", "--http", v6.as_str()], "botlink talks only to the Ting server on this machine"),
            (&["ping", "--http", url.as_str(), "--socket", "/tmp/s.sock"], "give at most one of them"),
        ] {
            let (code, out) = bot(&ServeEnv::default(), args, Some(Path::new("/")), "");
            assert_eq!(code, 64, "{args:?}");
            let out = out.unwrap();
            assert_eq!(out["ok"], json!(false));
            assert!(out["error"].as_str().unwrap().contains(part), "{args:?}: {out}");
        }
        let accepted = listener.accept();
        assert!(accepted.is_err(), "nothing may connect");
    }

    #[test]
    fn zit_the_operations_over_http() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("bot-cmd-http");
        let repo = init_repo(&tmp.path.join("repo"));
        let state = tmp.path.join("state");
        let daemon = start(&state, env!("CARGO_PKG_VERSION"));
        let port = daemon.http_port.expect("the test server serves HTTP");
        let recorded = ServeEnv {
            state_dir: Some(state.display().to_string()),
            ..ServeEnv::default()
        };
        let url = format!("http://localhost:{port}/mcp");
        let ping = |endpoint: String, count: usize| {
            Some(json!({"ok": true, "transport": "http", "endpoint": endpoint, "toolCount": count, "build": env!("CARGO_PKG_VERSION")}))
        };
        for (env, args, want) in [
            (&recorded, vec!["ping", "--http"], (0, ping(format!("http://127.0.0.1:{port}/mcp"), 1))),
            (&ServeEnv::default(), vec!["ping", "--http", url.as_str()], (0, ping(url.clone(), 1))),
            (
                &recorded,
                vec!["rpc", "--http", r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#],
                (0, Some(json!({"jsonrpc": "2.0", "id": 7, "result": {}}))),
            ),
            (
                &recorded,
                vec!["rpc", "--http", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#],
                (0, None),
            ),
            (
                &recorded,
                vec!["rpc", "--http", r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#],
                (
                    1,
                    Some(json!({"ok": false, "error": "botlink --http opens its own session, so an initialize frame is refused"})),
                ),
            ),
        ] {
            assert_eq!(bot(env, &args, Some(&repo), ""), want, "{args:?}");
        }
        let (code, out) = bot(&recorded, &["list", "--http"], Some(&repo), "");
        assert_eq!((code, out.unwrap()["tools"][0]["name"].clone()), (0, json!("explore")));
        let (code, out) = bot(&recorded, &["call", "explore", r#"{"projectPath":"src"}"#, "--http"], Some(&repo), "");
        assert_eq!(code, 0);
        let text = out.unwrap()["content"][0]["text"].as_str().unwrap().to_string();
        let echoed: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(echoed["projectPath"], json!(repo.join("src")));
        daemon.stop();
    }
}
