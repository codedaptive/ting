//! bin/run-harness.sh from a sandbox, against the fake adapter. After proven stop and log archival, a run's repo, index,
//! state and home go; raw answers including the index answer, substitutions, archived logs and caches stay. Index, stop,
//! archive or scenario failure fails the run; unproved stop or archive failure retains resources. Unowned marked folders
//! and links are left as they are.
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use crate::test_dir::TestDir;

use super::{base_env, build_sandbox, fake_log, run_sh, set_var, ShRun};

#[path = "logs_env.rs"]
mod logs_env;
#[path = "logs_sandbox.rs"]
mod logs_sandbox;
#[path = "logs_tests.rs"]
pub(super) mod logs_tests;

pub(super) fn harness(root: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    // These cases check cleanup, so a single representative raw answer is enough.
    let parity = root.join("crates/tessera-parity/tests/parity");
    fs::write(parity.join("queries.tsv"), "node\tmcp-client\tMcpClient\n").unwrap();
    run_sh(&parity.join("bin/run-harness.sh"), args, env)
}

fn assert_tool_logs(run: &Path) {
    for (name, bytes) in [
        ("builder.log", "builder log: cold build\n"),
        ("server.log", "server log: serving\n"),
    ] {
        assert_eq!(
            fs::read_to_string(run.join("tool-logs").join(name)).unwrap(),
            bytes
        );
    }
}

#[test]
fn cleanup_run_harness_removes_its_repo_state_home_and_scenario_repos_and_keeps_answers_and_caches()
{
    let root = TestDir::new("cleanup-run-ok");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let env = base_env(&root.path, &commit);
    let out = harness(&root.path, &["tessera"], &env);
    assert_eq!(out.code, 0, "run-harness failed: {}", out.stderr);
    let run = root.path.join("work/runs/tessera");
    for gone in [
        "repo",
        "state",
        "home",
        "scen/sync-after-edits/repo",
        "scen/sync-after-edits/state",
    ] {
        assert!(
            !run.join(gone).exists(),
            "{} survived the run",
            run.join(gone).display()
        );
    }
    assert_tool_logs(&run);
    assert_tool_logs(&run.join("scen/sync-after-edits"));
    for kept in [
        "raw/node/mcp-client.txt",
        "raw/index/build.txt",
        "subst.tsv",
        "normalise.log",
    ] {
        assert!(
            run.join(kept).exists(),
            "{} is gone after the run",
            run.join(kept).display()
        );
    }
    let answers = root.path.join("work/answers/tessera");
    assert!(
        answers.join("node/mcp-client.txt").exists(),
        "the normalised answers are gone"
    );
    assert!(answers.join("index/build.txt").exists(), "the normalised index answer is gone");
    assert!(!run.join("cold-build.txt").exists(), "the obsolete cold-build answer remains");
    let skipped = fs::read_to_string(answers.join("skipped.tsv")).unwrap_or_default();
    assert!(
        !skipped.lines().any(|l| l.starts_with("index\tbuild\t")),
        "index/build was skipped: {skipped}"
    );
    assert!(
        root.path.join("work/corpus/.git").exists(),
        "the corpus cache was removed"
    );
}

#[test]
fn cleanup_an_index_failure_removes_the_run_repo_and_stops_the_tool() {
    let root = TestDir::new("cleanup-run-index");
    let commit = build_sandbox(&root.path, &[]);
    let mut env = base_env(&root.path, &commit);
    let run = root.path.join("work/runs/tessera");
    let repo = run.join("repo").display().to_string();
    set_var(&mut env, "FAKE_INDEX_FAIL", "1");
    set_var(&mut env, "FAKE_STOP_SEES", &repo);
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_ne!(out.code, 0, "run-harness exited 0 after its index failed");
    assert!(
        !run.join("repo").exists(),
        "the repo of the failed index survived the run"
    );
    let log = fake_log(&root.path);
    assert!(
        log.lines().any(|l| l == "stop"),
        "the tool was not stopped after the index failed: {log}"
    );
    assert!(
        log.lines().any(|l| l == format!("stop-sees yes {repo}")),
        "the stop did not see the repo: {log}"
    );
    assert_tool_logs(&run);
}

#[path = "run_failures.rs"]
mod run_failures;
