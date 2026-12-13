//! `<program> botlink` as a cloud agent runs it: the real binary, one process per operation, against a
//! real machine server. The server runs in this test process with the fake `explore` tool
//! (so an answer needs no index), in a state dir of the test's own, so the machine's own server is never
//! touched; one test has the binary start its own server, which serves the tools lane's tools. Stdout
//! must be exactly one JSON line (or nothing), whatever the outcome.

use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::time::SystemTime;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;

/// A machine server of this release for `state`, in this process, serving the fake `explore`.
fn start_server(state: &Path) -> Daemon {
    std::fs::create_dir_all(state).unwrap();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(crate::echo::Echo));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let paths = ServerPaths::for_state_dir(&::server_host::daemon::TING, state).unwrap();
    Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap()
}

/// Runs `program` (the binary, or a link to it) with `args` from `cwd`, the state dir `state` and the extra
/// environment `extra`; returns the exit code and stdout's one JSON value (None when stdout is empty).
fn run(
    program: &Path,
    args: &[&str],
    cwd: &Path,
    state: &Path,
    extra: &[(&str, &str)],
) -> (i32, Option<Value>) {
    let out = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .env("CCTING_STATE_DIR", state)
        .env_remove("CCTING_MCP_TOOLS")
        .envs(extra.iter().copied())
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .expect("run ccting");
    let text = String::from_utf8(out.stdout).unwrap();
    let code = out.status.code().unwrap_or(-1);
    if text.is_empty() {
        return (code, None);
    }
    assert_eq!(text.matches('\n').count(), 1, "one JSON line: {text}");
    (
        code,
        Some(serde_json::from_str(text.trim_end()).expect("stdout is JSON")),
    )
}

fn ccting() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_ccting"))
}

#[test]
fn validation_ping_list_call_and_rpc_reach_the_machine_server() {
    let _slot = process_slot(true);
    let r = crate::repo::Repo::new("botlink-ops");
    let state = r.dir.join("state");
    let daemon = start_server(&state);
    let bot = |args: &[&str], extra: &[(&str, &str)]| {
        let mut all = vec!["botlink"];
        all.extend_from_slice(args);
        run(&ccting(), &all, &r.repo(), &state, extra)
    };

    let (code, out) = bot(&["ping"], &[]);
    let socket = daemon.socket_path.to_str().unwrap();
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"ok": true, "transport": "socket", "endpoint": socket, "toolCount": 1, "build": env!("CARGO_PKG_VERSION")})
    );

    let (code, out) = bot(&["list"], &[]);
    assert_eq!(code, 0);
    let out = out.unwrap();
    assert_eq!(out["tools"][0]["name"], json!("explore"));
    assert_eq!(out["tools"][0]["inputSchema"]["type"], json!("object"));
    // The allowlist of the botlink process applies, as for any client.
    let (_, out) = bot(&["list"], &[("CCTING_MCP_TOOLS", "node")]);
    assert_eq!(out.unwrap(), json!({"tools": []}));

    let (code, out) = bot(&["call", "explore", r#"{"projectPath":"src/app"}"#], &[]);
    assert_eq!(code, 0);
    let text = out.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    let echoed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(echoed["projectPath"], json!(r.repo().join("src/app")));

    let (code, out) = bot(&["call", "explore"], &[]);
    assert_eq!(code, 0);
    assert_eq!(
        out.unwrap(),
        json!({"content": [{"type": "text", "text": MISSING_PROJECT_PATH_TEXT}]})
    );

    let (code, out) = bot(
        &["rpc", r#"{"jsonrpc":"2.0","id":5,"method":"tools/list"}"#],
        &[],
    );
    assert_eq!(code, 0);
    let out = out.unwrap();
    assert_eq!(out["id"], json!(5));
    assert_eq!(
        out["result"]["tools"][0]["name"],
        json!("explore")
    );
    daemon.stop();
}

#[cfg(unix)]
#[test]
fn validation_a_non_local_address_is_refused_with_64_and_nothing_starts() {
    let _slot = process_slot(true);
    let r = crate::repo::Repo::new("botlink-refused");
    let state = r.dir.join("state");
    let _server = StopServer {
        state: state.clone(),
        created: SystemTime::now(),
    };
    for args in [
        &["botlink", "ping", "--socket", "http://example.com:4242"][..],
        &["botlink", "list", "--socket", "10.0.0.1:4242"],
        &["botlink", "call", "explore", "--http", "http://example.com"],
    ] {
        let (code, out) = run(&ccting(), args, &r.repo(), &state, &[]);
        assert_eq!(code, 64, "{args:?}");
        assert_eq!(out.unwrap()["ok"], json!(false), "{args:?}");
    }
    assert!(!state.exists(), "no server was started");
}

#[cfg(unix)]
#[test]
fn validation_a_link_named_program_botlink_starts_the_machine_server_when_none_runs() {
    let _slot = process_slot(true);
    let r = crate::repo::Repo::new("botlink-argv0");
    let state = r.dir.join("state");
    let link = r.dir.join(format!("{}-botLink", shared::PROGRAM_NAME));
    std::os::unix::fs::symlink(ccting(), &link).unwrap();
    let _server = StopServer {
        state: state.clone(),
        created: SystemTime::now(),
    };
    let (code, out) = run(&link, &["ping"], &r.repo(), &state, &[]);
    assert_eq!(code, 0, "{out:?}");
    let out = out.unwrap();
    assert_eq!(out["transport"], json!("socket"));
    // The binary's own server lists exactly explore for a session without an explicit allowlist.
    assert_eq!(out["toolCount"], json!(1));
    let (code, out) = run(&link, &["botlink", "list"], &r.repo(), &state, &[]);
    assert_eq!(code, 0, "{out:?}");
    let out = out.unwrap();
    let tools = out["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1, "{out}");
    assert_eq!(tools[0]["name"], json!("explore"), "{out}");
    assert!(!tools[0]["description"].as_str().unwrap().is_empty());
    assert!(tools[0]["inputSchema"].is_object());
    assert_eq!(tools[0]["inputSchema"]["type"], json!("object"));
}

#[cfg(unix)]
/// Waits for this guard's discoverable servers to exit before Repo deletes their state directory.
struct StopServer {
    state: PathBuf,
    created: SystemTime,
}

#[cfg(unix)]
impl Drop for StopServer {
    fn drop(&mut self) {
        crate::server::stop_servers::stop_servers_of(&self.state, self.created);
    }
}
