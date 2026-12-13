//! Served query rows map to one botlink MCP call (a `--fresh` row with `fresh: true`) or one raw CLI call for
//! the `-j` rows, checkpoint rows, and the five CLI-only rows: cli-explore, context, affected, implementations, cycles.
//! Both routes run in the clone with the sandbox home and state.
use serde_json::{json, Value};

use super::{
    botlink_json, fake_calls, mcp_result, query_row, run_adapter, side_dir, side_env, side_path,
};

pub(super) fn assert_maps(tool: &str, id: &str, mut want: Value) {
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

/// The CLI-only rows, JSON switches and checkpoints each reach one raw CLI call.
fn cli_rows() {
    type Row = (&'static str, &'static str, &'static [&'static str]);
    let rows: &[Row] = &[
        ("cli-explore", "codex-memory-file", &["explore", "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift", "--max-files", "1"]),
        ("context", "outbox-insert", &["context", "how does the outbox store insert entries"]),
        ("affected", "outbox-store-depth1", &["affected", "packages/kits/ConvergenceKit/Sources/ConvergenceKit/Outbox/OutboxStore.swift", "-d", "1"]),
        ("implementations", "embedding-provider", &["implementations", "EmbeddingProvider"]),
        ("cycles", "repo", &["cycles"]),
        ("search", "memory-store-json", &["query", "MemoryStore", "-l", "5", "-j"]),
        ("callers", "insert-entry-json", &["callers", "insertEntry", "-l", "5", "-j"]),
        ("impact", "codex-memory-store-json", &["impact", "CodexMemoryStore", "-j"]),
        ("files", "queuekit-json", &["files", "--filter", "packages/kits/QueueKit", "-j"]),
        ("checkpoint", "plain", &["checkpoint", "."]),
        ("checkpoint", "fresh", &["checkpoint", "--fresh", "."]),
        ("checkpoint", "json", &["checkpoint", "-j", "."]),
        ("status", "json", &["status", "-j", "."]),
    ];
    let named = rows.iter().map(|&(tool, id, args)| (format!("{tool}/{id}"), (tool, id, args)));
    crate::cases::check(3, named, |(tool, id, args)| assert_cli_maps(tool, id, args));
}

case_table! {
    zit_cli_only_list_contains_exactly_the_contract_routes,
    zit_cli_only_route_maps_query_rows_and_rejects_other_tools,
    cli_rows,
}
