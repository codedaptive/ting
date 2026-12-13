use super::fixture::{fork_fixture, query, rows};
use crate::cleanup::run_sh;
use serde_json::{json, Value};
use std::{fs, path::Path};

fn zit_fork_cli_routes_cli_only_names_and_arguments() {
    let dir = fork_fixture();
    let repo = dir.path.join("repo").display().to_string();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh");
    let env = vec![
        ("PATH".into(), std::env::var("PATH").unwrap()),
        ("PARITY_FORK".into(), dir.path.join("fork").display().to_string()),
        ("PARITY_STATE".into(), dir.path.join("state").display().to_string()),
        ("PARITY_HOME".into(), dir.path.join("home").display().to_string()),
        ("FAKE_LOG".into(), dir.path.join("fork.log").display().to_string()),
    ];
    for (i, (tool, command, args)) in [
        ("cli-explore", "explore", vec!["a file", "--max-files", "1"]),
        ("context", "context", vec!["a task"]),
        ("affected", "affected", vec!["a file", "-d", "1"]),
        ("implementations", "implementations", vec!["EmbeddingProvider"]),
        ("cycles", "cycles", vec![]),
    ].into_iter().enumerate() {
        let mut tokens = vec!["fork", "query", repo.as_str(), tool];
        tokens.extend(args.iter().copied());
        let run = run_sh(&script, &tokens, &env);
        assert_eq!(run.code, 0, "{tool}: {}{}", run.stdout, run.stderr);
        let log = fs::read_to_string(dir.path.join("fork.log")).unwrap();
        let calls: Vec<Value> = log.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        let mut expected = vec![command];
        expected.extend(args);
        assert_eq!(calls.len(), i + 1);
        assert_eq!(calls[i]["argv"], json!(expected), "{tool}");
    }
}

fn zit_fork_mcp_skips_cli_only_rows_without_starting_fork() {
    let dir = fork_fixture();
    let all = rows();
    for (tool, id) in [("cli-explore", "codex-memory-file"), ("context", "outbox-insert"),
        ("affected", "outbox-store-depth1"), ("implementations", "embedding-provider"), ("cycles", "repo")] {
        let row = all.iter().find(|r| r[0] == tool && r[1] == id)
            .unwrap_or_else(|| panic!("queries.tsv has no row {tool}/{id}"));
        let run = query(&dir.path, tool, &row[2..], false);
        assert_eq!(run.code, 4, "{tool}/{id}: {}{}", run.stdout, run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr.lines().last(), Some(format!("fork: skipped: no MCP tool: {tool}").as_str()));
        assert!(!dir.path.join("fork.log").exists(), "{tool}/{id}: fork was started");
    }
}

fn fork_mcp_skips_checkpoint_rows_without_starting_fork() {
    let dir = fork_fixture();
    let matching: Vec<_> = rows().into_iter().filter(|r| r[0] == "checkpoint").collect();
    assert_eq!(matching.len(), 3);
    for row in matching {
        let run = query(&dir.path, &row[0], &row[2..], false);
        assert_eq!(run.code, 4, "{}: {}{}", row[1], run.stdout, run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP tool: checkpoint"));
        assert!(!dir.path.join("fork.log").exists());
    }
}

fn fork_mcp_skips_json_cli_flags_without_starting_fork() {
    let dir = fork_fixture();
    let matching: Vec<_> = rows().into_iter().filter(|r| r[0] != "checkpoint" && r[2..].iter().any(|x| x == "-j")).collect();
    assert_eq!(matching.len(), 5);
    for row in matching {
        let run = query(&dir.path, &row[0], &row[2..], false);
        assert_eq!(run.code, 4, "{}/{}: {}{}", row[0], row[1], run.stdout, run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP form: -j"));
        assert!(!dir.path.join("fork.log").exists());
    }
}

fn fork_mcp_skips_unknown_tools_without_starting_fork() {
    let dir = fork_fixture();
    let run = query(&dir.path, "unknown", &[], false);
    assert_eq!(run.code, 4, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP tool: unknown"));
    assert!(!dir.path.join("fork.log").exists());
}

case_table! {
    zit_fork_cli_routes_cli_only_names_and_arguments,
    zit_fork_mcp_skips_cli_only_rows_without_starting_fork,
    fork_mcp_skips_checkpoint_rows_without_starting_fork,
    fork_mcp_skips_json_cli_flags_without_starting_fork,
    fork_mcp_skips_unknown_tools_without_starting_fork,
}
