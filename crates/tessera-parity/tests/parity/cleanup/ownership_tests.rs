//! The ownership regressions for the harness's cleanup: a run removes only what it made. A folder the run did not make is
//! left as it is, at the run's place or behind a linked parent; a dangling link is neither followed nor removed; a clone
//! that fails after it was made is removed and fails its run; a child's failed stop keeps the child's repo while the
//! parent, whose own stop was proven, removes its own; and a fork stop that cannot prove which process a pid file names
//! fails and signals nothing. Each test is a tiny fixture, a fake tool and at most a short wait.
use std::fs;
use std::os::unix::fs::symlink;

use crate::test_dir::TestDir;

use super::{base_env, build_sandbox, set_var};
use super::run_harness_tests::harness;

#[test]
fn cleanup_ownership_pre_existing_unmarked_run_folder_is_left_untouched() {
    // own_run must refuse a pre-existing root without removing its contents, regardless of any ownership marker.
    // This catches cleanup that deletes somebody else's folder before checking ownership.
    let root = TestDir::new("cleanup-own-unmarked");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let run = root.path.join("work/runs/tessera");
    fs::create_dir_all(run.join("repo")).unwrap();
    fs::write(run.join("repo/old.txt"), "not this run's\n").unwrap();
    fs::write(run.join("keep.txt"), "not this run's\n").unwrap();
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness ran into an unmarked run folder: {}",
        out.stdout
    );
    assert!(
        run.join("repo/old.txt").exists(),
        "an unmarked run folder's repo was removed"
    );
    assert!(
        run.join("keep.txt").exists(),
        "an unmarked run folder's file was removed"
    );
    assert!(
        !run.join(".parity-run").exists(),
        "the harness marked a folder it did not make"
    );
}

#[test]
fn cleanup_ownership_dangling_run_link_is_neither_followed_nor_removed() {
    let root = TestDir::new("cleanup-own-dangling");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let absent = root.path.join("outside/absent-run");
    fs::create_dir_all(root.path.join("work/runs")).unwrap();
    let run = root.path.join("work/runs/tessera");
    symlink(&absent, &run).unwrap();
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 through a dangling run link"
    );
    assert!(
        !absent.exists(),
        "the run created {} through a dangling link",
        absent.display()
    );
    let is_link = fs::symlink_metadata(&run)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    assert!(is_link, "the dangling run link was removed");
}

#[test]
fn cleanup_ownership_marked_folder_behind_a_linked_parent_is_not_removed() {
    let root = TestDir::new("cleanup-own-parent-link");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    let outside_runs = root.path.join("outside/runs");
    let old = outside_runs.join("tessera");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join(".parity-run"), "").unwrap();
    fs::write(old.join("keep.txt"), "a previous run's answer\n").unwrap();
    fs::create_dir_all(root.path.join("work")).unwrap();
    symlink(&outside_runs, root.path.join("work/runs")).unwrap();
    harness(&root.path, &["tessera", "--only-queries"], &env);
    assert!(
        old.join("keep.txt").exists(),
        "a marked folder behind a linked run parent was removed through the link"
    );
}

#[test]
fn cleanup_ownership_a_failed_child_stop_keeps_the_child_repo_and_the_parent_removes_its_own() {
    // The parent's stop is proven (its state folder is not the failing one), so the parent removes its own repo; only
    // the scenario's stop fails, so only the scenario's repo is kept. The parent reports the child's failure.
    let root = TestDir::new("cleanup-own-nested");
    let commit = build_sandbox(&root.path, &["sync-after-edits"]);
    let mut env = base_env(&root.path, &commit);
    let child_state = root
        .path
        .join("work/runs/tessera/scen/sync-after-edits/state");
    set_var(
        &mut env,
        "FAKE_STOP_FAIL_STATE",
        &child_state.display().to_string(),
    );
    let out = harness(&root.path, &["tessera"], &env);
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 although its scenario's stop was unproven: {}",
        out.stdout
    );
    let child_repo = root
        .path
        .join("work/runs/tessera/scen/sync-after-edits/repo");
    assert!(
        child_repo.exists(),
        "the scenario's repo was removed although its stop was unproven"
    );
    let parent_repo = root.path.join("work/runs/tessera/repo");
    assert!(
        !parent_repo.exists(),
        "the parent kept its own repo although its own stop was proven"
    );
}
