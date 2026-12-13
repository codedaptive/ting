//! Unit 1 behaviour 6: `cli` runs the binary unmapped in <dir> (its exit and stdout are the verb's), `call` sends the
//! given neutral tool name and JSON through botlink and unwraps the answer, `sync` runs `tessera sync` in <dir>. Each
//! botlink call is made once: Tessera's refusal of an unknown tool is the answer.
use serde_json::json;

use super::{botlink_json, fake_calls, mcp_result, run_adapter, side_dir, side_env, side_path};

fn cli_runs_the_binary_in_dir_unmapped() {
    let dir = side_dir("cli");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", "raw out\n");
    dir.write("fake/code", "5");
    let run = run_adapter(
        &dir.path,
        &["cli", &repo, "node", "Foo", "-f", "a b"],
        &side_env(&dir.path),
    );
    assert_eq!((run.code, run.stdout.as_str()), (5, "raw out\n"), "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["node", "Foo", "-f", "a b"]);
    assert_eq!(calls[0].cwd, repo);
}

/// The stdout of `tessera botlink call` (exit 1) when the server refuses `tool` as unknown: the JSON-RPC error
/// (crates/server-host/src/protocol/session_tools_call.rs:53) inside botlink's failure object.
fn unknown_tool(tool: &str) -> String {
    let error = json!({"code": -32602, "message": format!("Unknown tool: {tool}")});
    json!({"ok": false, "error": format!("tool error: {error}")}).to_string()
}

fn call_asks_the_bare_name_once_and_its_answer_stands() {
    let ready = mcp_result("ready", false);
    let no_reply = json!({"ok": false, "error": "no response received"}).to_string();
    let tool_error = mcp_result("Unknown tool: status", true);
    // A second reply is ready for the unknown rows, so a call made again would answer `ready`.
    let rows: [(&str, &str, Vec<(String, &str)>, &[&str], (i32, &str)); 5] = [
        ("answered", "status", vec![(ready.clone(), "0")], &["status"], (0, "ready\n")),
        ("unknown", "status", vec![(unknown_tool("status"), "1"), (ready.clone(), "0")], &["status"], (2, "")),
        ("a failed exchange", "status", vec![(no_reply, "1")], &["status"], (2, "")),
        ("a tool error", "status", vec![(tool_error, "2")], &["status"], (1, "Unknown tool: status\n")),
        ("a query, unknown", "callees", vec![(unknown_tool("callees"), "1"), (ready.clone(), "0")],
            &["callees"], (2, "")),
    ];
    for (label, tool, replies, names, expected) in rows {
        let dir = side_dir("call");
        let repo = side_path(&dir.path, "repo");
        for (n, (reply, code)) in replies.iter().enumerate() {
            dir.write(&format!("fake/reply.{}", n + 1), reply);
            dir.write(&format!("fake/code.{}", n + 1), code);
        }
        let args = json!({"projectPath": repo}).to_string();
        let argv: Vec<&str> = match tool {
            "callees" => vec!["query", &repo, "callees", "Foo"],
            _ => vec!["call", &repo, tool, &args],
        };
        let run = run_adapter(&dir.path, &argv, &side_env(&dir.path));
        assert_eq!((run.code, run.stdout.as_str()), expected, "{label}: {run:?}");
        let calls = fake_calls(&dir.path);
        let called: Vec<&str> = calls.iter().map(|call| call.args.get(2).map_or("", String::as_str)).collect();
        assert_eq!(called, names, "{label}: {calls:?}");
        let sent = botlink_json(&calls[0], names[0]);
        for (call, name) in calls.iter().zip(names) {
            assert_eq!(call.cwd, repo, "{label}");
            assert_eq!(botlink_json(call, name), sent, "{label}: the JSON is sent unchanged");
        }
    }
}

fn sync_runs_tessera_sync_in_dir() {
    let dir = side_dir("sync");
    let repo = side_path(&dir.path, "repo");
    let run = run_adapter(&dir.path, &["sync", &repo], &side_env(&dir.path));
    assert_eq!(run.code, 0, "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["sync"]);
    assert_eq!(calls[0].cwd, repo);
}

case_table! {
    cli_runs_the_binary_in_dir_unmapped,
    call_asks_the_bare_name_once_and_its_answer_stands,
    sync_runs_tessera_sync_in_dir,
}
