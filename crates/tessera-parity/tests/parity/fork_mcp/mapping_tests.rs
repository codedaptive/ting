use std::collections::BTreeSet;
use std::fs;
use serde_json::{json, Value};
use super::fixture::{fork_fixture, query, rows};

// Map the entire corpus in one Node invocation. No launcher participates in argument parsing.
fn fork_mcp_maps_every_supported_query_row() {
    let f = "apps/mootx01/rust/src/commands/mod.rs";
    let kit = "packages/kits/QueueKit";
    let cases = vec![
        ("explore", "codex-memory-file", json!({"query":"apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift","maxFiles":1})),
        ("explore", "outbox-insert", json!({"query":"how does the outbox store insert entries","maxFiles":3})),
        ("explore", "mcp-client", json!({"query":"McpClient DaemonHttp","maxFiles":2})),
        ("explore", "codex-memory-file.fresh", json!({"query":"apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift","maxFiles":1,"fresh":true})),
        ("explore", "codex-memory-file.checkpoint", json!({"query":"apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift","maxFiles":1,"checkpoint":true})),
        ("node", "codex-memory-store", json!({"symbol":"CodexMemoryStore","includeCode":true})),
        ("node", "mcp-client", json!({"symbol":"McpClient","includeCode":true})),
        ("node", "dispatch-in-file", json!({"symbol":"dispatch","file":f,"includeCode":true})),
        ("node", "commands-mod-symbols", json!({"file":f,"symbolsOnly":true})),
        ("node", "commands-mod-lines", json!({"file":f,"offset":20,"limit":40})),
        ("node", "codex-memory-store.fresh", json!({"symbol":"CodexMemoryStore","includeCode":true,"fresh":true})),
        ("node", "codex-memory-store.checkpoint", json!({"symbol":"CodexMemoryStore","includeCode":true,"checkpoint":true})),
        ("search", "memory-store", json!({"query":"MemoryStore","limit":10})),
        ("search", "insert-entry-methods", json!({"query":"insertEntry","kind":"method"})),
        ("search", "daemon-http", json!({"query":"DaemonHttp","limit":5})),
        ("search", "memory-store.fresh", json!({"query":"MemoryStore","limit":10,"fresh":true})),
        ("search", "memory-store.checkpoint", json!({"query":"MemoryStore","limit":10,"checkpoint":true})),
        ("callers", "insert-entry", json!({"symbol":"insertEntry","limit":10})),
        ("callers", "dispatch", json!({"symbol":"dispatch","file":f})),
        ("callers", "insert-entry.fresh", json!({"symbol":"insertEntry","limit":10,"fresh":true})),
        ("callers", "insert-entry.checkpoint", json!({"symbol":"insertEntry","limit":10,"checkpoint":true})),
        ("callees", "dispatch", json!({"symbol":"dispatch","file":f})),
        ("callees", "insert-entry", json!({"symbol":"insertEntry","limit":10})),
        ("callees", "dispatch.fresh", json!({"symbol":"dispatch","file":f,"fresh":true})),
        ("impact", "codex-memory-store", json!({"symbol":"CodexMemoryStore"})),
        ("impact", "dispatch-depth1", json!({"symbol":"dispatch","file":f,"depth":1})),
        ("impact", "codex-memory-store.fresh", json!({"symbol":"CodexMemoryStore","fresh":true})),
        ("impact", "codex-memory-store.checkpoint", json!({"symbol":"CodexMemoryStore","checkpoint":true})),
        ("files", "queuekit-flat", json!({"path":kit,"format":"flat"})),
        ("files", "queuekit-grouped", json!({"path":kit,"format":"grouped"})),
        ("files", "rust-cli-tree", json!({"path":"apps/mootx01/rust","format":"tree"})),
        ("files", "command-pattern", json!({"path":"apps/mootx01","pattern":"**/*Command.swift","format":"flat"})),
        ("status", "text", json!({})),
        ("grep", "codex-memory-store", json!({"pattern":"CodexMemoryStore","in":"apps/mootx01"})),
        ("grep", "fn-dispatch-fixed", json!({"pattern":"fn dispatch(","fixed":true})),
        ("grep", "insert-entry-icase", json!({"pattern":"insertentry","ignore_case":true,"in":"packages/kits/ConvergenceKit"})),
        ("grep", "insert-entry-strict", json!({"pattern":"insertEntry","strict":true,"in":"packages/kits"})),
        ("grep", "outbox-json", json!({"pattern":"OutboxStore","json":true,"in":"packages/kits/ConvergenceKit/Sources"})),
        ("blast", "base", json!({"base":"df3fc8295"})),
        ("blast", "base-depth1", json!({"base":"df3fc8295","depth":1})),
        ("blast", "base-strict", json!({"base":"df3fc8295","strict":true})),
        ("blast", "near-base-json", json!({"base":"c4374d046","format":"json"})),
        ("blast", "base-markdown", json!({"base":"df3fc8295","format":"markdown"})),
        ("blast", "last-commit", json!({})),
        ("orphans", "base", json!({"base":"df3fc8295"})),
        ("orphans", "base-json", json!({"base":"df3fc8295","format":"json"})),
        ("orphans", "older-base", json!({"base":"327bdf570"})),
        ("suspects", "top10", json!({"limit":10})),
        ("suspects", "top5-edges2", json!({"limit":5,"maxEdgesPerTarget":2})),
        ("suspects", "top5-json", json!({"limit":5,"format":"json"})),
    ];
    let rows = rows();
    let supported: BTreeSet<_> = rows.iter().filter(|r| !["checkpoint", "cli-explore", "context", "affected", "implementations", "cycles"].contains(&r[0].as_str()) && !r[2..].iter().any(|x| x == "-j"))
        .map(|r| (r[0].as_str(), r[1].as_str())).collect();
    assert_eq!(supported, cases.iter().map(|(t, id, _)| (*t, *id)).collect());
    let script = r#"
        import { mcpArgs } from './tests/parity/tool/mcp_args.mjs';
        const rows = JSON.parse(process.argv[1]);
        console.log(JSON.stringify(rows.map(([tool, id, ...tokens]) => mcpArgs(tool, tokens, '/repo'))));
    "#;
    let output = std::process::Command::new("node")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--input-type=module", "-e", script, &json!(rows).to_string()])
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let answers: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answers.len(), rows.len());
    for (tool, id, mut want) in cases {
        let i = rows.iter().position(|r| r[0] == tool && r[1] == id).unwrap();
        want["projectPath"] = json!("/repo");
        assert_eq!(answers[i], json!({"arguments": want}), "{tool}/{id}");
    }
}

#[test]
fn fork_mcp_launches_once_with_the_clone_and_isolated_state() {
    let dir = fork_fixture();
    let repo = dir.path.join("repo");
    let run = query(&dir.path, "node", &["McpClient".into()], false);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let answer: Value = serde_json::from_str(&run.stdout).unwrap();
    assert_eq!(answer, json!({"name":"codegraph_node","arguments":{
        "projectPath":repo, "symbol":"McpClient", "includeCode":true
    }}));
    let log = fs::read_to_string(dir.path.join("fork.log")).unwrap();
    let call: Value = serde_json::from_str(&log).expect("exactly one launcher");
    assert_eq!(call, json!({"cwd":repo, "argv":["serve","--mcp"],
        "home":dir.path.join("home"), "state":dir.path.join("state")}));
}

fn fork_mcp_prints_error_text_and_exits_one() {
    let dir = fork_fixture();
    let run = query(&dir.path, "status", &[".".into()], true);
    assert_eq!(run.code, 1, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "fake MCP error\n");
}

case_table! {
    fork_mcp_maps_every_supported_query_row,
    fork_mcp_prints_error_text_and_exits_one,
}
