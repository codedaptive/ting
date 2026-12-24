// codechi:test zit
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
mod logs_tests;

fn harness(root: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    run_sh(&root.join("crates/tessera/tests/parity/bin/run-harness.sh"), args, env)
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

#[test]
fn cleanup_an_unproven_scenario_stop_fails_the_run_and_keeps_the_scenario_repo() {
    let root = TestDir::new("cleanup-run-stop");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "FAKE_STOP_FAIL", "1");
    let out = harness(&root.path, &["tessera"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a stop was unproven"
    );
    let scen_repo = root
        .path
        .join("work/runs/tessera/scen/sync-after-edits/repo");
    assert!(
        scen_repo.exists(),
        "the parent removed the scenario's retained repo"
    );
}

#[test]
fn cleanup_a_failing_scenario_fails_the_run() {
    let root = TestDir::new("cleanup-run-child");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    fs::write(
        root.path.join("crates/tessera/tests/parity/scenarios/zz-exits-3.sh"),
        "#!/bin/sh\necho 'zz: a scenario that fails on purpose'\nexit 3\n",
    )
    .unwrap();
    let out = harness(&root.path, &["tessera"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although a scenario exited 3"
    );
}

#[test]
fn cleanup_a_marked_run_folder_that_was_not_made_by_this_run_is_left_alone() {
    let root = TestDir::new("cleanup-run-marked");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let run = root.path.join("work/runs/tessera");
    fs::create_dir_all(&run).unwrap();
    fs::write(run.join(".parity-run"), "").unwrap();
    fs::write(run.join("keep.txt"), "a previous run's answer\n").unwrap();
    harness(&root.path, &["tessera", "--only-queries"], &env);
    assert!(
        run.join("keep.txt").exists(),
        "a marked folder that was not this run's was removed"
    );
}

#[test]
fn cleanup_a_run_folder_that_is_a_link_is_left_as_it_is() {
    let root = TestDir::new("cleanup-run-link");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let outside = root.path.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join(".parity-run"), "").unwrap();
    fs::write(outside.join("keep.txt"), "outside the run\n").unwrap();
    let run = root.path.join("work/runs/tessera");
    fs::create_dir_all(root.path.join("work/runs")).unwrap();
    symlink(&outside, &run).unwrap();
    harness(&root.path, &["tessera", "--only-queries"], &env);
    let is_link = fs::symlink_metadata(&run)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    assert!(is_link, "the run folder's link was removed");
    assert_eq!(
        fs::read_to_string(outside.join("keep.txt")).unwrap(),
        "outside the run\n"
    );
}

#[test]
fn zit_run_harness_lineage_selects_only_the_lineage_scenario_and_refuses_bad_forms() {
    let root = TestDir::new("run-harness-lineage");
    let commit = build_sandbox(&root.path, &["lineage", "sync-after-edits"]);
    let env = base_env(&root.path, &commit);
    let answers = root.path.join("lineage-answers");
    let out_dir = answers.to_str().unwrap();

    for (name, args) in [
        ("missing selector", vec!["tessera", "--lineage"]),
        ("missing output", vec!["tessera", "--lineage", "chosen"]),
        (
            "only queries",
            vec!["tessera", "--lineage", "chosen", "--out", out_dir, "--only-queries"],
        ),
        (
            "fork mcp",
            vec!["fork", "--lineage", "chosen", "--out", out_dir, "--mcp"],
        ),
    ] {
        let result = harness(&root.path, &args, &env);
        assert_eq!(result.code, 2, "{name}: stderr: {}", result.stderr);
        assert!(
            result.stderr.starts_with("usage: bin/run-harness.sh"),
            "{name}: stderr: {}",
            result.stderr
        );
    }

    let result = harness(
        &root.path,
        &["tessera", "--lineage", "elsewhere:any", "--out", out_dir],
        &env,
    );
    assert_eq!(result.code, 1, "lineage run: {}", result.stderr);
    let skipped = fs::read_to_string(answers.join("skipped.tsv")).unwrap();
    for row in [
        "index\tbuild\tnot run (--only-scenarios)",
        "scenarios\tsync-after-edits\tnot run (--lineage)",
    ] {
        assert!(skipped.lines().any(|line| line == row), "missing {row:?}: {skipped}");
    }
    let raw = root.path.join("work/runs/tessera/raw");
    assert!(!raw.join("index/build.txt").exists(), "index ran");
    assert!(
        !raw.join("scenarios/sync-after-edits.txt").exists(),
        "sync-after-edits ran"
    );
    assert_eq!(
        fs::read_to_string(raw.join("scenarios/lineage.txt")).unwrap_or_default(),
        "--- stderr ---\nlineage: unknown corpus in elsewhere:any\n--- exit 2 ---\n",
        "the lineage scenario did not run on the selector"
    );
}
