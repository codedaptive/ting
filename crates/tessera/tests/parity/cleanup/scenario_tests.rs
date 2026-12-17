// codechi:test zit
//! The scenarios run from a sandbox against the fake adapter. On success each removes the repos, state and home it
//! made, and its stop sees the repo still there. A stop that is not proven fails the scenario and keeps its repo. A
//! partial clone is removed and fails the scenario.
use std::fs;
use std::path::{Path, PathBuf};

use crate::test_dir::TestDir;

use super::copy_harness::copy_harness;
use super::{base_env, build_sandbox, fake_log, run_sh, set_var, ShRun};

/// Runs scenario `name` in a folder under `root` for the fork side (the fake adapter answers for it). Returns the
/// result and the scenario's folder.
pub(super) fn run_scenario(root: &Path, name: &str, env: &[(String, String)]) -> (ShRun, PathBuf) {
    let dir = root.join("scen").join(name);
    let script = root
        .join("crates/tessera/tests/parity/scenarios")
        .join(format!("{name}.sh"));
    (run_sh(&script, &["fork", dir.to_str().unwrap()], env), dir)
}

/// The sandbox's environment for scenario `name`, with the scenario's stop reporting whether its repo is still there.
pub(super) fn scenario_env(root: &Path, commit: &str, name: &str) -> Vec<(String, String)> {
    let mut env = base_env(root, commit);
    let repo = root
        .join("scen")
        .join(name)
        .join("repo")
        .display()
        .to_string();
    set_var(&mut env, "FAKE_STOP_SEES", &repo);
    env
}

fn assert_removed(dir: &Path, names: &[&str]) {
    for name in names {
        let path = dir.join(name);
        assert!(
            !path.exists(),
            "{} survived the scenario's success",
            path.display()
        );
    }
}

#[test]
fn cleanup_sync_after_edits_removes_its_repo_state_and_home_after_success() {
    let root = TestDir::new("cleanup-sync-ok");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let env = scenario_env(&root.path, &commit, "sync-after-edits");
    let (run, dir) = run_scenario(&root.path, "sync-after-edits", &env);
    assert_eq!(run.code, 0, "the scenario failed: {}", run.stderr);
    assert_removed(&dir, &["repo", "state", "home"]);
    let repo = dir.join("repo").display().to_string();
    let log = fake_log(&root.path);
    assert!(
        log.lines().any(|l| l == format!("stop-sees yes {repo}")),
        "the stop did not see the repo: {log}"
    );
}

#[test]
fn cleanup_builder_queue_removes_its_x_y_and_z_repos_after_success() {
    let root = TestDir::new("cleanup-queue-ok");
    let commit = build_sandbox(&root.path, &["builder-queue"]);
    let env = scenario_env(&root.path, &commit, "builder-queue");
    let (run, dir) = run_scenario(&root.path, "builder-queue", &env);
    assert_eq!(run.code, 0, "the scenario failed: {}", run.stderr);
    assert_removed(&dir, &["x", "y", "z"]);
}

#[test]
fn cleanup_worktree_copy_removes_its_repo_and_its_worktree_after_success() {
    let root = TestDir::new("cleanup-wt-ok");
    let commit = build_sandbox(&root.path, &["worktree-copy"]);
    let env = scenario_env(&root.path, &commit, "worktree-copy");
    let (run, dir) = run_scenario(&root.path, "worktree-copy", &env);
    assert_eq!(run.code, 0, "the scenario failed: {}", run.stderr);
    assert_removed(&dir, &["repo", "wt"]);
}

#[test]
fn cleanup_idle_close_removes_its_repo_after_success() {
    let root = TestDir::new("cleanup-idle-ok");
    let commit = build_sandbox(&root.path, &["idle-close"]);
    let env = scenario_env(&root.path, &commit, "idle-close");
    let (run, dir) = run_scenario(&root.path, "idle-close", &env);
    assert_eq!(run.code, 0, "the scenario failed: {}", run.stderr);
    assert_removed(&dir, &["repo"]);
}

#[test]
fn cleanup_a_failed_stop_fails_the_scenario_and_keeps_its_repo() {
    let root = TestDir::new("cleanup-stop-fail");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = scenario_env(&root.path, &commit, "sync-after-edits");
    set_var(&mut env, "FAKE_STOP_FAIL", "1");
    let (run, dir) = run_scenario(&root.path, "sync-after-edits", &env);
    assert_ne!(run.code, 0, "a scenario whose stop is unproven exited 0");
    assert!(
        dir.join("repo").exists(),
        "the repo was removed although the stop was unproven"
    );
}

#[test]
fn cleanup_a_partial_clone_is_removed_and_fails_the_scenario() {
    let root = TestDir::new("cleanup-partial");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = scenario_env(&root.path, &commit, "sync-after-edits");
    set_var(
        &mut env,
        "CORPUS_COMMIT",
        "0123456789abcdef0123456789abcdef01234567",
    );
    let (run, dir) = run_scenario(&root.path, "sync-after-edits", &env);
    assert_ne!(run.code, 0, "a scenario whose clone failed exited 0");
    assert!(
        !dir.join("repo").exists(),
        "the partial clone survived the failed scenario"
    );
}

#[test]
fn zit_copy_harness_copies_the_upstream_lock_byte_equal() {
    let root = TestDir::new("copy-harness-upstream");
    copy_harness(&root.path, &[]);

    for (name, source) in [
        (
            "package.json",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/parity/upstream/package.json"),
        ),
        (
            "package-lock.json",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/parity/upstream/package-lock.json"),
        ),
    ] {
        let copied = root.path.join("crates/tessera/tests/parity/upstream").join(name);
        assert!(copied.is_file(), "missing copied file: {}", copied.display());
        assert_eq!(fs::read(&copied).unwrap(), fs::read(source).unwrap(), "{name}");
    }
}
