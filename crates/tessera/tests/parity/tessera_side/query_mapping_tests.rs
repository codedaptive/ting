// codechi:test zit
//! Served query rows map to one botlink MCP call (a `--fresh` row with `fresh: true`) or one raw CLI call for
//! the `-j` rows, checkpoint rows, and the five CLI-only rows: cli-explore, context, affected, implementations, cycles.
//! Both routes run in the clone with the sandbox home and state.
use serde_json::{json, Value};

use super::{
    botlink_json, fake_calls, mcp_result, query_row, run_adapter, side_dir, side_env, side_path,
};

fn assert_maps(tool: &str, id: &str, mut want: Value) {
    let dir = side_dir("map");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", &mcp_result("an answer", false));
    let row = query_row(tool, id);
    let mut args = vec!["query", repo.as_str(), tool];
    args.extend(row.iter().map(String::as_str));
    let run = run_adapter(&dir.path, &args, &side_env(&dir.path));
    assert_eq!(run.code, 0, "{tool}/{id}: {run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{tool}/{id}: one Tessera process, saw {calls:?}");
    let call = &calls[0];
    assert_eq!(call.cwd, repo, "{tool}/{id}: botlink runs in <dir>");
    assert_eq!(call.home, side_path(&dir.path, "home"), "{tool}/{id}: HOME");
    assert_eq!(call.state, side_path(&dir.path, "state"), "{tool}/{id}: CCTING_STATE_DIR");
    want["projectPath"] = json!(repo);
    assert_eq!(botlink_json(call, tool), want, "{tool}/{id}: MCP arguments");
}

fn assert_cli_maps(tool: &str, id: &str, expected: &[&str]) {
    let dir = side_dir("map-cli");
    let repo = side_path(&dir.path, "repo");
    let row = query_row(tool, id);
    let mut args = vec!["query", repo.as_str(), tool];
    args.extend(row.iter().map(String::as_str));
    dir.write("fake/reply.1", "{\"content\":[{\"text\":\"unwrapped\"}]}\n");
    dir.write("fake/code.1", "7");
    let run = run_adapter(&dir.path, &args, &side_env(&dir.path));
    assert_eq!(run.code, 7, "{tool}/{id}: {run:?}");
    assert_eq!(run.stdout, "{\"content\":[{\"text\":\"unwrapped\"}]}\n");
    assert_eq!(run.stderr, "");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{tool}/{id}: {calls:?}");
    let call = &calls[0];
    assert_eq!(call.args, expected);
    assert_eq!(call.cwd, repo);
    assert_eq!(call.home, side_path(&dir.path, "home"));
    assert_eq!(call.state, side_path(&dir.path, "state"));
}

#[test]
fn zit_cli_only_list_contains_exactly_the_contract_routes() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/cli_only.tsv");
    let contents = std::fs::read_to_string(path).unwrap();
    let mut rows: Vec<_> = contents.lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .collect();
    rows.sort_unstable();
    assert_eq!(rows, vec![
        "affected\taffected",
        "cli-explore\texplore",
        "context\tcontext",
        "cycles\tcycles",
        "implementations\timplementations",
    ]);
}

#[test]
fn zit_cli_only_route_maps_query_rows_and_rejects_other_tools() {
    let module = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity/tool/tessera_args.mjs");
    let rows = json!([
        ["cli-explore", query_row("cli-explore", "codex-memory-file")],
        ["context", query_row("context", "outbox-insert")],
        ["affected", query_row("affected", "outbox-store-depth1")],
        ["implementations", query_row("implementations", "embedding-provider")],
        ["cycles", query_row("cycles", "repo")],
        ["search", query_row("search", "memory-store")],
    ]);
    let script = format!(
        "import {{ cliOnlyRoute }} from {}; console.log(JSON.stringify(JSON.parse(process.argv[1]).map(([tool, tokens]) => cliOnlyRoute(tool, tokens))));",
        serde_json::to_string(module.to_str().unwrap()).unwrap(),
    );
    let output = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script, &rows.to_string()])
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let actual: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(actual, json!([
        {"cli": ["explore", "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift", "--max-files", "1"]},
        {"cli": ["context", "how does the outbox store insert entries"]},
        {"cli": ["affected", "packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift", "-d", "1"]},
        {"cli": ["implementations", "EmbeddingProvider"]},
        {"cli": ["cycles"]},
        null,
    ]));
}

#[test]
fn zit_cli_only_rows_reach_tessera_cli_once() {
    assert_cli_maps(
        "cli-explore",
        "codex-memory-file",
        &["explore", "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift", "--max-files", "1"],
    );
    assert_cli_maps("context", "outbox-insert", &["context", "how does the outbox store insert entries"]);
    assert_cli_maps(
        "affected",
        "outbox-store-depth1",
        &["affected", "packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift", "-d", "1"],
    );
    assert_cli_maps("implementations", "embedding-provider", &["implementations", "EmbeddingProvider"]);
    assert_cli_maps("cycles", "repo", &["cycles"]);
}

#[test]
fn search_json_row_maps_to_raw_query_cli() {
    assert_cli_maps("search", "memory-store-json", &["query", "MemoryStore", "-l", "5", "-j"]);
}

#[test]
fn callers_json_row_maps_to_raw_callers_cli() {
    assert_cli_maps("callers", "insert-entry-json", &["callers", "insertEntry", "-l", "5", "-j"]);
}

#[test]
fn impact_json_row_maps_to_raw_impact_cli() {
    assert_cli_maps("impact", "codex-memory-store-json", &["impact", "CodexMemoryStore", "-j"]);
}

#[test]
fn files_json_row_maps_to_raw_files_cli() {
    assert_cli_maps("files", "queuekit-json", &["files", "--filter", "packages/kits/QueueKit", "-j"]);
}

const MOD_RS: &str = "apps/mootx01/rust/src/commands/mod.rs";

#[test]
fn node_rows_map_to_fork_mcp_arguments() {
    let code = |symbol: &str| json!({"symbol": symbol, "includeCode": true});
    assert_maps("node", "codex-memory-store", code("CodexMemoryStore"));
    assert_maps("node", "mcp-client", code("McpClient"));
    assert_maps("node", "dispatch-in-file", json!({"symbol": "dispatch", "file": MOD_RS, "includeCode": true}));
    assert_maps("node", "commands-mod-symbols", json!({"file": MOD_RS, "symbolsOnly": true}));
    assert_maps("node", "commands-mod-lines", json!({"file": MOD_RS, "offset": 20, "limit": 40}));
    assert_maps(
        "node",
        "codex-memory-store.checkpoint",
        json!({"symbol": "CodexMemoryStore", "includeCode": true, "checkpoint": true}),
    );
}

#[test]
fn search_rows_map_to_fork_mcp_arguments() {
    assert_maps("search", "memory-store", json!({"query": "MemoryStore", "limit": 10}));
    assert_maps("search", "insert-entry-methods", json!({"query": "insertEntry", "kind": "method"}));
    assert_maps("search", "daemon-http", json!({"query": "DaemonHttp", "limit": 5}));
    assert_maps(
        "search",
        "memory-store.checkpoint",
        json!({"query": "MemoryStore", "limit": 10, "checkpoint": true}),
    );
}

#[test]
fn callers_rows_map_to_fork_mcp_arguments() {
    assert_maps("callers", "insert-entry", json!({"symbol": "insertEntry", "limit": 10}));
    assert_maps("callers", "dispatch", json!({"symbol": "dispatch", "file": MOD_RS}));
    assert_maps(
        "callers",
        "insert-entry.checkpoint",
        json!({"symbol": "insertEntry", "limit": 10, "checkpoint": true}),
    );
}

#[test]
fn callees_rows_map_to_fork_mcp_arguments() {
    assert_maps("callees", "dispatch", json!({"symbol": "dispatch", "file": MOD_RS}));
    assert_maps("callees", "insert-entry", json!({"symbol": "insertEntry", "limit": 10}));
}

#[test]
fn impact_rows_map_to_fork_mcp_arguments() {
    assert_maps("impact", "codex-memory-store", json!({"symbol": "CodexMemoryStore"}));
    assert_maps("impact", "dispatch-depth1", json!({"symbol": "dispatch", "file": MOD_RS, "depth": 1}));
    assert_maps(
        "impact",
        "codex-memory-store.checkpoint",
        json!({"symbol": "CodexMemoryStore", "checkpoint": true}),
    );
}

#[test]
fn files_rows_map_to_fork_mcp_arguments() {
    let kit = "packages/kits/QueueKit";
    assert_maps("files", "queuekit-flat", json!({"path": kit, "format": "flat"}));
    assert_maps("files", "queuekit-grouped", json!({"path": kit, "format": "grouped"}));
    assert_maps("files", "rust-cli-tree", json!({"path": "apps/mootx01/rust", "format": "tree"}));
    assert_maps(
        "files",
        "command-pattern",
        json!({"path": "apps/mootx01", "pattern": "**/*Command.swift", "format": "flat"}),
    );
}

#[test]
fn status_text_row_maps_to_project_path_only() {
    assert_maps("status", "text", json!({}));
}

const CODEX_MEMORY: &str = "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift";

#[test]
fn explore_rows_map_to_fork_mcp_arguments() {
    assert_maps("explore", "codex-memory-file", json!({"query": CODEX_MEMORY, "maxFiles": 1}));
    assert_maps(
        "explore",
        "outbox-insert",
        json!({"query": "how does the outbox store insert entries", "maxFiles": 3}),
    );
    assert_maps("explore", "mcp-client", json!({"query": "McpClient DaemonHttp", "maxFiles": 2}));
    assert_maps(
        "explore",
        "codex-memory-file.checkpoint",
        json!({"query": CODEX_MEMORY, "maxFiles": 1, "checkpoint": true}),
    );
}

#[test]
fn grep_rows_map_to_fork_mcp_arguments() {
    assert_maps("grep", "codex-memory-store", json!({"pattern": "CodexMemoryStore", "in": "apps/mootx01"}));
    assert_maps("grep", "fn-dispatch-fixed", json!({"pattern": "fn dispatch(", "fixed": true}));
    assert_maps(
        "grep",
        "insert-entry-icase",
        json!({"pattern": "insertentry", "ignore_case": true, "in": "packages/kits/ConvergenceKit"}),
    );
    assert_maps(
        "grep",
        "insert-entry-strict",
        json!({"pattern": "insertEntry", "strict": true, "in": "packages/kits"}),
    );
    assert_maps(
        "grep",
        "outbox-json",
        json!({"pattern": "OutboxStore", "json": true, "in": "packages/kits/ConvergenceKit/Sources"}),
    );
}

/// queries.tsv's six blast rows reach Tessera's MCP blast tool with the arguments the fork's MCP set records for them
/// (fork_mcp/mapping_tests.rs; parity-counted-run-hygiene U5, 116608af).
#[test]
fn blast_rows_map_to_fork_mcp_arguments() {
    assert_maps("blast", "base", json!({"base": "df3fc8295"}));
    assert_maps("blast", "base-depth1", json!({"base": "df3fc8295", "depth": 1}));
    assert_maps("blast", "base-strict", json!({"base": "df3fc8295", "strict": true}));
    assert_maps("blast", "near-base-json", json!({"base": "c4374d046", "format": "json"}));
    assert_maps("blast", "base-markdown", json!({"base": "df3fc8295", "format": "markdown"}));
    assert_maps("blast", "last-commit", json!({}));
}

#[test]
fn zit_orphans_rows_map_to_fork_mcp_arguments() {
    assert_maps("orphans", "base", json!({"base": "df3fc8295"}));
    assert_maps("orphans", "base-json", json!({"base": "df3fc8295", "format": "json"}));
    assert_maps("orphans", "older-base", json!({"base": "327bdf570"}));
}

/// Each `--fresh` row reaches MCP as its plain row's arguments with `fresh: true` (parity-route-served-2, contract 1).
#[test]
fn fresh_rows_map_to_mcp_with_fresh_true() {
    assert_maps("search", "memory-store.fresh", json!({"query": "MemoryStore", "limit": 10, "fresh": true}));
    assert_maps("node", "codex-memory-store.fresh", json!({"symbol": "CodexMemoryStore", "includeCode": true, "fresh": true}));
    assert_maps("callers", "insert-entry.fresh", json!({"symbol": "insertEntry", "limit": 10, "fresh": true}));
    assert_maps("callees", "dispatch.fresh", json!({"symbol": "dispatch", "file": MOD_RS, "fresh": true}));
    assert_maps("impact", "codex-memory-store.fresh", json!({"symbol": "CodexMemoryStore", "fresh": true}));
    assert_maps("explore", "codex-memory-file.fresh", json!({"query": CODEX_MEMORY, "maxFiles": 1, "fresh": true}));
}

/// The suspects rows reach `botlink call suspects` with the fork's MCP arguments (contract 2).
#[test]
fn suspects_rows_map_to_fork_mcp_arguments() {
    assert_maps("suspects", "top10", json!({"limit": 10}));
    assert_maps("suspects", "top5-edges2", json!({"limit": 5, "maxEdgesPerTarget": 2}));
    assert_maps("suspects", "top5-json", json!({"limit": 5, "format": "json"}));
}

/// Every checkpoint row is one raw CLI `checkpoint` call, output and exit code passed through, no botlink (contract 3).
#[test]
fn checkpoint_rows_map_to_raw_checkpoint_cli() {
    assert_cli_maps("checkpoint", "plain", &["checkpoint", "."]);
    assert_cli_maps("checkpoint", "fresh", &["checkpoint", "--fresh", "."]);
    assert_cli_maps("checkpoint", "json", &["checkpoint", "-j", "."]);
}

/// `status json` is the CLI's `status -j .`; `status text` stays MCP (status_text_row_maps_to_project_path_only)
/// (contract 4).
#[test]
fn status_json_row_maps_to_raw_status_cli() {
    assert_cli_maps("status", "json", &["status", "-j", "."]);
}
