// codechi:test rit
//! `serve --mcp` end to end through the CLI's `serve_command` and an in-process machine server, with a fake tool (`echo`) in a git repository
//! fixture (`repo`): launch settings (the anchor from `-p` or the working directory, `--focus`) reach the session
//! and the tool. `process_slot` coordinates the tests that start processes; `affected_route` runs `affected --help`
//! through `cli::run` and proves through the built binary that `affected` reads piped stdin only under `--stdin`; `partial_answer_sign` checks CLI answers in sparse folders (each command through the built
//! binary and a machine server); `routed_tool_commands` runs `explore`, `node` text and `suspects` through the
//! built binary, and `tool_form_commands` runs `blast` and `orphans`; `nav_through_server` runs the navigation
//! commands through the built binary and a machine server; `cli_same_answer` compares `callers` and `impact` answers with MCP and checks `affected`'s;
//! `server_answered_commands` runs `context`, `affected`
//! and `grep` the same way, and `server_index_walk` runs commands from below a 0-byte index file; `project_seed` runs `project seed` through `project_command`, and `project_register` runs
//! `project register` through the built binary and a machine server; `project_register_command` runs `project
//! register` through `project_command` and an in-process machine server over git working copies; `project_register_base_check` runs `project register` through the
//! built binary and a machine server against bad and good bases. The other tests that run the built binary are in
//! tests/validation/server, and
//! tests/validation/main.rs includes `process_slot`, `hold_slot`, `repo` and `echo` by path.
//! `cli_server` shares the machine-server fixture with server tests.
//! `symbol_folder_line` checks symbol folder revisions in text; `xiu_commands` checks the Xiu tool-form commands
//! against their server answers; `masked_status_text` and
//! `masked_status_json` mask the status fields that vary (paths, sizes, times, versions) and, in text, collapse the
//! kind rows for the CLI integration tests. `index_commands_through_server` checks unlock, index and symlinked init;
//! `ignored_repo_offer` checks the offer to include nested ignored repositories; `affected_held_build` checks an
//! unfinished index, and `first_build_note` checks commands during a first build.
//! `grep_limit` runs `grep --limit` and the cut-short line through the built binary and a machine server.

mod affected_held_build;
mod affected_route;
mod catch_up_ends;
mod cli_same_answer;
mod cli_server;
mod cli_support_resolve_project_path;
mod dispatch;
mod echo;
mod first_build_note;
mod grep_limit;
mod hold_slot;
mod ignored_repo_offer;
mod index_commands_through_server;
mod index_state_masked;
#[cfg(target_os = "macos")]
mod masked_status_json;
#[cfg(target_os = "macos")]
mod masked_status_text;
// Its proof that no command opens the index runs each command under macOS `sandbox-exec`.
#[cfg(target_os = "macos")]
mod no_cli_index_open;
mod nav_through_server;
mod overlay_sync_note;
mod partial_answer_sign;
mod process_slot;
mod process_slot_tests;
mod prompt_hook_quiet;
mod project_register;
mod project_register_base_check;
mod project_register_command;
mod project_seed;
mod repo;
mod routed_tool_commands;
mod server_answered_commands;
mod server_index_walk;
mod settle_index;
mod status_built_layer_idle_builder;
mod status_incomplete_layer;
mod status_overlay_base_reindex;
mod status_stale_layer;
mod status_unbuilt_base;
mod symbol_folder_line;
mod tool_form_commands;
mod wait_for_catch_up;
mod xiu_commands;

use crate::echo::Echo;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;
use ::cli_support::ServeMode;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use std::path::Path;
use ::cli_support::glyphs_for_terminal;
use ::cli_host::serve_command;
use ::cli_support::ServeEnv;
use ::server_core::protocol::ToolRegistry;

fn registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    registry
}

/// How long `serve_case` waits for each next reply before failing the test. It guards against a hang only and
/// measures nothing: the proxy answers the handshake and the listings from its own session, and the in-process
/// server answers the echo tool in well under a second, so a reply missing after a minute is lost, not slow.
const REPLY_WAIT: Duration = Duration::from_secs(60);

struct RunningDaemon(Daemon);
impl Drop for RunningDaemon {
    fn drop(&mut self) { self.0.stop(); }
}

fn serve(args: &[&str], cwd: &Path, requests: &[Value]) -> (i32, Vec<Value>, String) {
    serve_with_tools(args, cwd, None, requests)
}

fn serve_with_tools(args: &[&str], cwd: &Path, tools: Option<&str>, requests: &[Value]) -> (i32, Vec<Value>, String) {
    serve_case(args, cwd, tools, None, requests, false)
}

fn serve_case(args: &[&str], cwd: &Path, tools: Option<&str>, no_daemon: Option<&str>, requests: &[Value], offline: bool) -> (i32, Vec<Value>, String) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let fixture = Repo::new(&format!("serve-machine-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let state = if offline {
        let file = fixture.dir.join("file");
        std::fs::write(&file, "not a directory").unwrap();
        file.join("state")
    } else {
        fixture.dir.join("state")
    };
    let _daemon = if offline { None } else {
        std::fs::create_dir_all(&state).unwrap();
        let engine = Engine::new(registry(), OpenProjects::new(open_fake_project(), None));
        let paths = ServerPaths::for_state_dir(&state).unwrap();
        Some(RunningDaemon(Daemon::start(&paths, engine, env!("CARGO_PKG_VERSION"), None).unwrap()))
    };
    let env = ServeEnv {
        mode: ServeMode::Proxy,
        state_dir: Some(state.to_string_lossy().into_owned()),
        ppid_poll: Some("0".into()),
        no_watchdog: Some("1".into()),
        daemon_retry: Some("0".into()),
        no_daemon: no_daemon.map(String::from),
        tools: tools.map(String::from),
        ..ServeEnv::default()
    };
    let (input, mut writer) = std::io::pipe().unwrap();
    let (output, out) = std::io::pipe().unwrap();
    for request in requests { writeln!(writer, "{request}").unwrap(); }
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let cwd = cwd.to_path_buf();
    let (finished, completion) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut err = Vec::new();
        let code = serve_command(
            &args, &cwd, registry(), &env, false, BufReader::new(input), out, &mut err,
        );
        let _ = finished.send((code, String::from_utf8(err).unwrap()));
    });
    // The replies are read before `writer` is dropped: the proxy, as the fork's, ends at stdin EOF and drops
    // the replies it has not written yet. The lines come through a thread so each wait is bounded, and a
    // reply that never comes fails the test instead of hanging it; a closed output (a refused launch) ends the
    // reading with the replies so far.
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            if sent.send(line).is_err() {
                return;
            }
        }
    });
    let mut replies: Vec<Value> = Vec::new();
    while replies.len() < requests.len() {
        match received.recv_timeout(REPLY_WAIT) {
            Ok(line) => replies.push(serde_json::from_str(&line.unwrap()).unwrap()),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => panic!(
                "serve --mcp gave {} of {} replies and no other within {REPLY_WAIT:?}",
                replies.len(),
                requests.len()
            ),
        }
    }
    drop(writer);
    let (code, err) = completion.recv_timeout(REPLY_WAIT).unwrap_or_else(|error| {
        panic!("serve --mcp worker did not complete within {REPLY_WAIT:?}: {error}")
    });
    replies.sort_by_key(|reply| reply["id"].as_u64());
    (code, replies, err)
}

fn call(id: u64, project_path: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": project_path}}})
}

fn text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn the_working_directory_anchors_the_session_and_the_focus_reaches_the_tool() {
    let _slot = process_slot(false);
    let r = Repo::new("cwd");
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}});
    let (code, replies, err) = serve(
        &["--mcp", "--focus", "src/", "--focus=lib", "--focus", "src"],
        &r.repo().join("src"),
        &[init, call(1, "app"), call(2, "/")],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        replies[0]["result"]["serverInfo"]["name"],
        json!("ccting")
    );
    let echoed: Value = serde_json::from_str(&text(&replies[1])).unwrap();
    assert_eq!(
        echoed,
        json!({"projectPath": r.repo().join("src/app"), "focus": ["src", "lib"]})
    );
    assert!(
        text(&replies[2]).contains(&format!("launched in, {},", r.repo().display())),
        "{}",
        text(&replies[2])
    );
}

#[test]
fn the_path_option_overrides_the_working_directory_as_the_launch_directory() {
    let _slot = process_slot(false);
    let r = Repo::new("path");
    let elsewhere = std::env::temp_dir();
    let (code, replies, _) = serve(
        &["--mcp", "-p", r.repo().to_str().unwrap()],
        &elsewhere,
        &[call(1, "src")],
    );
    assert_eq!(code, 0);
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["projectPath"], json!(r.repo().join("src")));
    assert_eq!(echoed["focus"], json!([]));
}

#[test]
fn a_whole_repository_focus_is_no_focus_and_too_many_focus_values_are_refused() {
    let _slot = process_slot(false);
    let r = Repo::new("focus");
    let (_, replies, _) = serve(
        &["--mcp", "--focus", "src", "--focus", "."],
        &r.repo(),
        &[call(1, "src")],
    );
    let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
    assert_eq!(echoed["focus"], json!([]));
    let mut many = vec!["--mcp"];
    for _ in 0..65 {
        many.extend(["--focus", "src"]);
    }
    let (code, replies, err) = serve(&many, &r.repo(), &[call(1, "src")]);
    assert_eq!(code, 1);
    assert!(replies.is_empty());
    assert_eq!(
        err,
        format!(
            "{} --focus was given 65 times; at most 64 are allowed\n",
            glyphs_for_terminal().err
        )
    );
}

#[test]
fn the_processs_tool_allowlist_decides_the_listing_and_refuses_what_it_leaves_out() {
    let _slot = process_slot(false);
    let r = Repo::new("tools");
    let list = json!({"jsonrpc": "2.0", "id": 0, "method": "tools/list"});
    let path = r.repo();
    let path = path.to_str().unwrap();
    let (_, replies, _) = serve_with_tools(&["--mcp"], &r.repo(), None, &[list.clone()]);
    assert_eq!(
        replies[0]["result"]["tools"][0]["name"],
        json!("explore")
    );
    let (code, replies, err) =
        serve_with_tools(&["--mcp"], &r.repo(), Some("node"), &[list, call(1, path)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(replies[0]["result"]["tools"], json!([]));
    assert_eq!(
        replies[1]["result"],
        json!({"content": [{"type": "text", "text": "Error: Tool explore is not enabled for this session (CCTING_MCP_TOOLS)"}], "isError": true})
    );
}

#[test]
fn zit_no_daemon_set_even_empty_is_ignored_with_one_line_and_the_session_goes_through_the_server() {
    let _slot = process_slot(false);
    let repo = Repo::new("ignored-no-daemon");
    for value in ["", "1"] {
        let (code, replies, err) = serve_case(&["--mcp"], &repo.repo(), None, Some(value), &[call(1, ".")], false);
        assert_eq!(code, 0, "{err}");
        let echoed: Value = serde_json::from_str(&text(&replies[0])).unwrap();
        assert_eq!(echoed["projectPath"], json!(repo.repo()));
        assert_eq!(err, "CCTING_NO_DAEMON is ignored: this command answers through the Ting server.\n", "value {value:?}");
    }
}

#[test]
fn zit_with_no_server_each_call_is_answered_with_why_and_no_index_is_opened() {
    let _slot = process_slot(false);
    let repo = Repo::new("offline-no-index");
    let requests = [
        json!({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{}}),
        json!({"jsonrpc":"2.0", "id":1, "method":"tools/list"}),
        call(2, "."),
        json!({"jsonrpc":"2.0", "id":3, "method":"ping"}),
    ];
    let (code, replies, err) = serve_case(&["--mcp"], &repo.repo(), None, None, &requests, true);
    assert_eq!(code, 0, "{err}");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "ccting");
    assert_eq!(replies[1]["result"]["tools"][0]["name"], "explore");
    assert_eq!(replies[2]["error"]["code"], -32603);
    assert!(replies[2]["error"]["message"].as_str().unwrap().starts_with("cannot reach or start the Ting server: "));
    assert_eq!(replies[3]["result"], json!({}));
    assert!(!repo.repo().join(::store::location::DEFAULT_INDEX_DIR).exists());
}
