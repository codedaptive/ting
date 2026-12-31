// codechi:test rit
//! The MCP server driven over a pipe with a fake tool: `serve_lines` runs on its own thread, reading requests
//! from one OS pipe and writing answers to another, as a client's stdio would. `machine_server` drives the
//! machine server over its Unix socket. `serve_real_tools` serves the tools lane's tools over a real index.
//! `checkpoint_cli` runs the built binary's `checkpoint` command over a real index through a machine server of its
//! own. `orphans_cli` runs the built binary's `orphans` command the same way. `botlink_starts_server` checks that botlink starts a machine server for socket and HTTP pings;
//! `botlink_no_stderr` that botlink never writes stderr, whether it fails or succeeds.
//! `serve_mcp_ping_without_server` that `serve --mcp` answers `ping` while no server has said hello.
//! `local_ipc_round_trip` drives the server's local connection (Unix socket, Windows named pipe).
//! `xiu_part_b` and `xiu_part_c` compare Xiu CLI and MCP answers over the real index built by `xiu_fixture`,
//! and check each text answer's `Index:` tail and, where owed, its completeness line against the JSON.
//! `cli_command_first_open_sync` checks catch-up of an old index opened by a CLI control request.
//! `prompt_hook_first_open` compares prompt-hook answers before and after the server holds a project.
//! `cli_index_dir` checks CLI index-folder selection and the machine server's MCP folder.
//! `cut_short_callers` checks MCP callers answers from an incomplete index while a build is reported.
//! `stop_signal_at_publish` checks shutdown when SIGTERM arrives as the server lock appears.

// These CLI fixtures are shared with this binary; some of their other helpers are unused here.
#[allow(dead_code)]
#[path = "../cli/catch_up_ends.rs"] mod catch_up_ends;
#[allow(dead_code)]
#[path = "../cli/cli_server.rs"] mod cli_server;
#[allow(dead_code)]
#[path = "../cli/hold_slot.rs"] mod hold_slot;
#[allow(dead_code)]
#[path = "../cli/index_state_masked.rs"] mod index_state_masked;
#[allow(dead_code)]
#[path = "../cli/process_slot.rs"] mod process_slot;
#[allow(dead_code)]
#[path = "../cli/wait_for_catch_up.rs"] mod wait_for_catch_up;
mod xiu_fixture;
mod xiu_part_b;
mod xiu_part_c;

mod barrier_tool;
mod botlink_no_stderr;
mod botlink_starts_server;
mod builder_fresh_sync_paths;
mod call_waits_for_head_sync;
mod checkpoint_cli;
mod cli_command_first_open_sync;
mod cli_index_dir;
mod count_changes_part_real;
mod cut_short_callers;
mod daemon_start_hello;
mod fake_tool;
mod first_call_cold_start;
mod fixture;
mod housekeeping_own_generation;
mod http_fixture;
mod http_server;
mod local_ipc_round_trip;
mod machine_server;
mod never_queue_status;
mod never_queue_sync;
mod orphans_cli;
mod own_layer_published;
mod own_layer_source_live;
mod prompt_hook_first_open;
mod second_daemon_refused;
mod sensitive_unbuilt_refusal;
mod serve_mcp_ping_without_server;
mod serve_real_tools;
mod server_core_nearest_index_root;
mod session_side_by_side;
mod status_fresh_worktree_queued;
mod status_lineage;
mod status_layered_store_format;
mod status_lineage_ceiling_late;
mod status_lineage_depth_cost;
mod status_locked_db;
mod status_queued_first_build;
mod status_cut_short;
mod status_json_names_index_state;
mod status_stacked_level_deadline;
mod stop_signal_at_publish;
mod worker_answers_as_in_thread;

use fake_tool::EchoTool;
use fixture::{git, init_repo, TempDir};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::anchor::MISSING_PROJECT_PATH_TEXT;
use ::server_host::protocol::serve_lines;
use ::server_host::protocol::Session;
use ::server_core::protocol::ToolRegistry;

/// One client of a server running on a thread: requests go in through a pipe, answers come back through one.
struct Client {
    to_server: Option<std::io::PipeWriter>,
    from_server: BufReader<std::io::PipeReader>,
    server: Option<std::thread::JoinHandle<std::io::Result<()>>>,
}

impl Client {
    fn start(session: Session) -> Client {
        let (server_in, to_server) = std::io::pipe().expect("pipe");
        let (from_server, server_out) = std::io::pipe().expect("pipe");
        let server = std::thread::spawn(move || {
            serve_lines(&session, BufReader::new(server_in), server_out)
        });
        Client {
            to_server: Some(to_server),
            from_server: BufReader::new(from_server),
            server: Some(server),
        }
    }

    fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        let writer = self.to_server.as_mut().expect("open");
        writeln!(writer, "{line}").expect("send");
        let mut answer = String::new();
        self.from_server.read_line(&mut answer).expect("answer");
        let reply: Value = serde_json::from_str(&answer).expect("JSON answer");
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }

    fn call_text(&mut self, id: u64, arguments: Value) -> String {
        let reply = self.request(
            id,
            "tools/call",
            json!({"name": "explore", "arguments": arguments}),
        );
        assert_eq!(reply["result"]["isError"], Value::Null, "{reply}");
        reply["result"]["content"][0]["text"]
            .as_str()
            .expect("text")
            .to_string()
    }

    /// Closes the server's stdin and waits for it to end, as a client exiting would.
    fn close(mut self) {
        drop(self.to_server.take());
        let ended = self
            .server
            .take()
            .expect("running")
            .join()
            .expect("no panic");
        assert!(ended.is_ok(), "{ended:?}");
    }
}

/// The JSON a fake tool answered with. Text that is not JSON is a refusal from the server instead (guidance
/// such as "outside the repository"), so the failure shows it.
fn json_text(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not the tool's JSON ({e}): {text}"))
}

#[test]
fn the_server_answers_a_client_over_a_pipe() {
    let tmp = TempDir::new("pipe");
    let repo = init_repo(&tmp.path.join("repo"));
    let wt = tmp.path.join("wt");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "wt", wt.to_str().unwrap()],
    );
    let other = init_repo(&tmp.path.join("other"));
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(EchoTool {
        calls: calls.clone(),
    }));
    let focus: Vec<String> = ["src/", "lib", "src"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut client = Client::start(Session::new(
        Some(resolve_repo_anchor(&repo.join("src"))),
        &focus,
        registry,
    ));

    let init = client.request(0, "initialize", json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}}));
    assert_eq!(init["result"]["protocolVersion"], json!("2024-11-05"));
    assert_eq!(init["result"]["capabilities"]["tools"], json!({}));
    assert_eq!(init["result"]["serverInfo"]["name"], json!("ccting"));
    assert!(init["result"]["instructions"]
        .as_str()
        .unwrap()
        .contains(MISSING_PROJECT_PATH_TEXT));

    let list = client.request(1, "tools/list", json!({}));
    assert_eq!(
        list["result"]["tools"][0]["name"],
        json!("explore")
    );
    assert_eq!(
        list["result"]["tools"][0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );

    assert_eq!(
        client.call_text(2, json!({"query": "x"})),
        MISSING_PROJECT_PATH_TEXT
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    // A relative projectPath resolves against the launch directory (repo/src); the focus reaches the tool.
    let echoed = json_text(&client.call_text(3, json!({"query": "x", "projectPath": "app"})));
    let app = repo.join("src/app").to_str().unwrap().to_string();
    assert_eq!(echoed["projectPath"], json!(app));
    assert_eq!(echoed["args"], json!({"query": "x", "projectPath": app}));
    assert_eq!(echoed["focus"], json!(["src", "lib"]));

    let in_wt = json_text(&client.call_text(4, json!({"query": "x", "projectPath": wt})));
    assert_eq!(in_wt["projectPath"], json!(wt.to_str().unwrap()));
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let outside = client.call_text(5, json!({"query": "x", "projectPath": other}));
    assert!(
        outside.contains("answers only for the repository it was launched in"),
        "{outside}"
    );
    assert!(outside.contains(repo.to_str().unwrap()), "{outside}");
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let unknown = client.request(
        6,
        "tools/call",
        json!({"name": "nope", "arguments": {"projectPath": repo}}),
    );
    assert_eq!(unknown["error"]["code"], json!(-32602));
    let missing = client.request(7, "no/such/method", json!({}));
    assert_eq!(
        missing["error"],
        json!({"code": -32601, "message": "Method not found: no/such/method"})
    );

    client.close();
}

#[test]
fn a_line_that_is_not_json_gets_a_parse_error_and_the_session_goes_on() {
    let mut client = Client::start(Session::new(None, &[], ToolRegistry::new()));
    let writer = client.to_server.as_mut().unwrap();
    writeln!(writer, "{{oops").unwrap();
    let mut answer = String::new();
    client.from_server.read_line(&mut answer).unwrap();
    let reply: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(
        reply,
        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error: invalid JSON"}})
    );
    assert_eq!(client.request(1, "ping", json!({}))["result"], json!({}));
    client.close();
}
mod mcp_status_deadline;
