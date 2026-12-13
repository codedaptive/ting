//! Harness routing and MCP golden capture using sandbox stand-ins.
use super::install_mcp_fakes;
use std::fs;
use std::path::Path;
use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, FORK_COMMIT};
use crate::test_dir::TestDir;

const QUERIES: &str = "node\tmcp-client\tMcpClient\nsearch\tdaemon-http\tDaemonHttp\t-l\t5\n";

fn setup(root: &Path) -> Vec<(String, String)> {
    let commit = build_sandbox(root, &["sync-after-edits"]);
    install_mcp_fakes(root);
    fs::write(root.join("crates/tessera-parity/tests/parity/queries.tsv"), QUERIES).unwrap();
    fs::create_dir_all(root.join("work/fork")).unwrap();
    fs::write(root.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    base_env(root, &commit)
}

fn fork_mcp_harness_indexes_then_writes_mcp_goldens_and_skips() {
    let dir = TestDir::new("fork-mcp-harness");
    let mut env = setup(&dir.path);
    set_var(&mut env, "FAKE_SKIP", "search");
    let run = run_sh(&dir.path.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"), &["fork", "--mcp"], &env);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let log = fs::read_to_string(dir.path.join("fake.log")).unwrap();
    let verbs: Vec<_> = log.lines().map(|l| l.split_whitespace().next().unwrap()).collect();
    assert!(verbs.iter().position(|v| *v == "index").unwrap() < verbs.iter().position(|v| *v == "mcp-query").unwrap(), "{log}");
    assert!(!verbs.contains(&"query"), "{log}");
    let run_dir = dir.path.join("work/runs/fork-mcp");
    assert!(run_dir.join("index-build.txt").exists());
    assert!(!run_dir.join("raw/index/build.txt").exists());
    assert!(!run_dir.join("raw/scenarios/sync-after-edits.txt").exists());
    let out = dir.path.join("crates/tessera-parity/tests/parity/golden/fork-mcp");
    assert!(out.join("node/mcp-client.txt").exists());
    assert!(!out.join("search/daemon-http.txt").exists());
    let skipped = fs::read_to_string(out.join("skipped.tsv")).unwrap();
    let lines: Vec<_> = skipped.lines().collect();
    assert!(lines.contains(&"index\tbuild\tCLI index, not an MCP tool (golden/fork/index/build.txt)"), "{skipped}");
    assert!(lines.contains(&"scenarios\tsync-after-edits\tnot run (--mcp: queries only)"), "{skipped}");
    assert!(lines.contains(&"search\tdaemon-http\tno MCP tool: search"), "{skipped}");
}

fn fork_mcp_harness_rejects_tessera_before_creating_a_run() {
    let dir = TestDir::new("fork-mcp-tessera");
    let env = setup(&dir.path);
    let run = run_sh(&dir.path.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"), &["tessera", "--mcp"], &env);
    assert_eq!(run.code, 2, "{}{}", run.stdout, run.stderr);
    assert!(!dir.path.join("work/runs").exists());
}

fn fork_mcp_plain_fork_still_uses_cli_query() {
    let dir = TestDir::new("fork-mcp-plain");
    let env = setup(&dir.path);
    let run = run_sh(&dir.path.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"), &["fork", "--only-queries"], &env);
    assert_eq!(run.code, 0, "{}{}", run.stdout, run.stderr);
    let log = fs::read_to_string(dir.path.join("fake.log")).unwrap();
    assert!(log.lines().any(|line| line.starts_with("query ")), "{log}");
    assert!(!log.lines().any(|line| line.starts_with("mcp-query ")), "{log}");
}

case_table! {
    fork_mcp_harness_indexes_then_writes_mcp_goldens_and_skips,
    fork_mcp_harness_rejects_tessera_before_creating_a_run,
    fork_mcp_plain_fork_still_uses_cli_query,
}
