//! The scenarios run from a sandbox against the fake adapter. On success each removes the repos, state and home it
//! made, and its stop sees the repo still there. A stop that is not proven fails the scenario and keeps its repo. A
//! partial clone is removed and fails the scenario.
use std::path::{Path, PathBuf};

use crate::test_dir::TestDir;

use super::{base_env, build_sandbox, fake_log, run_sh, set_var, ShRun};

/// Runs scenario `name` in a folder under `root` for the fork side (the fake adapter answers for it). Returns the
/// result and the scenario's folder.
pub(super) fn run_scenario(root: &Path, name: &str, env: &[(String, String)]) -> (ShRun, PathBuf) {
    let dir = root.join("scen").join(name);
    let script = root
        .join("crates/tessera-parity/tests/parity/scenarios")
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

/// Each successful scenario removes exactly the resources its drive owns.
fn successful_scenarios() {
    let rows: &[(&str, &[&str])] = &[
        ("sync-after-edits", &["repo", "state", "home"]),
        ("builder-queue", &["x", "y", "z"]),
        ("worktree-copy", &["repo", "wt"]),
        ("idle-close", &["repo"]),
    ];
    crate::cases::check(4, rows.iter().map(|&(name, paths)| (name, (name, paths))), |(name, paths)| {
        let root = TestDir::new(name);
        let commit = build_sandbox(&root.path, &[name]);
        let env = scenario_env(&root.path, &commit, name);
        let (run, dir) = run_scenario(&root.path, name, &env);
        assert_eq!(run.code, 0, "the scenario failed: {}", run.stderr);
        assert_removed(&dir, paths);
        if name == "sync-after-edits" {
            let repo = dir.join("repo").display().to_string();
            let log = fake_log(&root.path);
            assert!(
                log.lines().any(|l| l == format!("stop-sees yes {repo}")),
                "the stop did not see the repo: {log}"
            );
        }
    });
}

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

case_table! {
    successful_scenarios,
    cleanup_a_failed_stop_fails_the_scenario_and_keeps_its_repo,
    cleanup_a_partial_clone_is_removed_and_fails_the_scenario,
}
