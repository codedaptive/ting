//! The ownership regressions for the harness's cleanup: a run removes only what it made. A folder the run did not make is
//! left as it is, at the run's place or behind a linked parent; a dangling link is neither followed nor removed; a clone
//! that fails after it was made is removed and fails its run; a child's failed stop keeps the child's repo while the
//! parent, whose own stop was proven, removes its own; and a fork stop that cannot prove which process a pid file names
//! fails and signals nothing. Each test is a tiny fixture, a fake tool and at most a short wait.
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::test_dir::TestDir;

use super::git::git;
use super::{
    base_env, build_sandbox, commit_tree, install_fake_fork, is_alive, run_sh, set_var,
    spawn_detached, wait_until, Reaper, ShRun, FORK_COMMIT,
};

fn adapter() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tool.sh")
}

fn harness(root: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    run_sh(&root.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"), args, env)
}

/// Makes the sandbox's git fail every checkout after the clone's folder is filled: a post-checkout hook, set as the
/// global hooks path in the sandbox home, writes the commit and the files it sees to `marker`, then exits 1. Git makes
/// a checkout's exit status its hook's, so the clone is left populated and the checkout fails.
fn fail_checkout_after_clone(root: &Path, marker: &Path) {
    let hooks = root.join("home/hooks");
    fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("post-checkout");
    let m = marker.display();
    let script = format!("#!/bin/sh\ngit rev-parse HEAD >'{m}' && git ls-files >>'{m}'\nexit 1\n");
    fs::write(&hook, script).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(
        root.join("home/.gitconfig"),
        format!("[core]\n\thooksPath = {}\n", hooks.display()),
    )
    .unwrap();
}

/// Proves the injected failure is what ended the checkout: the hook ran with the clone at `commit`, holding `file`.
fn assert_partial_checkout(marker: &Path, commit: &str, file: &str) {
    let text = fs::read_to_string(marker).unwrap_or_default();
    assert!(
        text.lines().next() == Some(commit) && text.lines().any(|l| l == file),
        "the checkout hook did not see a populated clone at {commit} holding {file}: {text:?}"
    );
}

/// A sandbox with one fixture language, as lang_harness_tests.rs sets it up. Returns the run's environment and the
/// sample's folder, whose HEAD is the commit samples.tsv pins.
fn lang_sandbox(root: &Path) -> (Vec<(String, String)>, PathBuf) {
    let corpus = build_sandbox(root, &[]);
    let sample = root.join("lang_test/owner__repo");
    let commit = commit_tree(&sample, &[("src/main.fx", "fn fixture() {}\n")]);
    fs::write(
        root.join("crates/tessera-parity/tests/parity/samples.tsv"),
        format!("# fixture\nfixturelang\thttps://example.invalid/owner/repo.git\t{commit}\tMIT\t1 file\tfixture\n"),
    )
    .unwrap();
    fs::write(
        root.join("crates/tessera-parity/tests/parity/lang-symbols.tsv"),
        "# fixture\nfixturelang\tfixturelang\tFixType\tfixtureFunc\tsrc/main.fx\tsrc\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("work/fork")).unwrap();
    fs::write(root.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    (base_env(root, &corpus), sample)
}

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

fn cleanup_ownership_run_harness_partial_clone_is_removed_and_fails_the_run() {
    let root = TestDir::new("cleanup-own-run-clone");
    let commit = build_sandbox(&root.path, &[]);
    let env = base_env(&root.path, &commit);
    // The cache holds the commit, so prepare-corpus passes; the clone's checkout is failed by a hook after it fills
    // the clone.
    let marker = root.path.join("checkout-hook.txt");
    fail_checkout_after_clone(&root.path, &marker);
    let out = harness(&root.path, &["tessera", "--only-queries"], &env);
    assert_partial_checkout(&marker, &commit, "packages/kits/QueueKit/Queue.swift");
    assert_ne!(
        out.code, 0,
        "run-harness exited 0 after its corpus clone failed"
    );
    let repo = root.path.join("work/runs/tessera/repo");
    assert!(
        !repo.exists(),
        "the partial clone {} survived the failed run",
        repo.display()
    );
}

fn cleanup_ownership_language_partial_clone_is_removed_and_fails_the_run() {
    let root = TestDir::new("cleanup-own-lang-clone");
    let (env, sample) = lang_sandbox(&root.path);
    // The sample is at its pinned commit, so sample_at passes; the checkout of its clone is failed by a hook after it
    // fills the clone.
    let marker = root.path.join("checkout-hook.txt");
    fail_checkout_after_clone(&root.path, &marker);
    let commit = git(&sample, &["rev-parse", "HEAD"]);
    let out = run_sh(
        &root.path.join("crates/tessera-parity/tests/parity/bin/lang-harness.sh"),
        &["fork", "fixturelang"],
        &env,
    );
    assert_partial_checkout(&marker, &commit, "src/main.fx");
    assert_ne!(
        out.code, 0,
        "lang-harness exited 0 after a language's clone failed: {}",
        out.stdout
    );
    let repo = root.path.join("work/runs/lang-fork/fixturelang/repo");
    assert!(
        !repo.exists(),
        "the partial clone {} survived the failed language run",
        repo.display()
    );
}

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

/// A fake fork with its state folder under `root`, and the environment its fork adapter runs in.
fn fork_setup(root: &Path) -> (PathBuf, PathBuf, Vec<(String, String)>) {
    let fork = root.join("fork");
    let state = root.join("state");
    let home = root.join("home");
    install_fake_fork(&fork);
    fs::create_dir_all(&state).unwrap();
    fs::create_dir_all(&home).unwrap();
    let env = vec![
        (
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_default(),
        ),
        (
            "TMPDIR".to_string(),
            std::env::temp_dir().display().to_string(),
        ),
        ("PARITY_FORK".to_string(), fork.display().to_string()),
        ("PARITY_STATE".to_string(), state.display().to_string()),
        ("PARITY_HOME".to_string(), home.display().to_string()),
    ];
    (fork, state, env)
}

/// Starts a fake builder that holds until TERM, and waits until its pid file parses as JSON with a numeric pid.
/// Returns its pid.
fn start_builder(root: &Path, fork: &Path, state: &Path, env: &[(String, String)]) -> u32 {
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state_arg = state.display().to_string();
    let pid = spawn_detached(
        root,
        &[
            "node",
            bin.as_str(),
            "hold",
            "builder",
            state_arg.as_str(),
            "respond",
        ],
        env,
    );
    assert!(
        wait_until(10, || {
            fs::read_to_string(state.join("builder.pid"))
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                .and_then(|v| v["pid"].as_u64())
                .is_some()
        }),
        "the fake builder did not start"
    );
    pid
}

fn cleanup_ownership_fake_fork_pid_file_is_complete_once_it_exists() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    // The fake holds its pid file's write back 1.5 s, so a pid file that can exist before it is complete is seen so.
    let root = TestDir::new("cleanup-own-pid-complete");
    let (fork, state, mut env) = fork_setup(&root.path);
    set_var(&mut env, "FAKE_PID_WRITE_DELAY_MS", "1500");
    let bin = fork.join("dist/bin/codegraph.js").display().to_string();
    let state_arg = state.display().to_string();
    let pid = spawn_detached(
        &root.path,
        &["node", bin.as_str(), "hold", "builder", state_arg.as_str(), "respond"],
        &env,
    );
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let pid_file = state.join("builder.pid");
    assert!(
        wait_until(10, || pid_file.exists()),
        "the fake builder did not write its pid file"
    );
    let text = fs::read_to_string(&pid_file).unwrap_or_default();
    let named = serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["pid"].as_u64());
    assert_eq!(
        named,
        Some(u64::from(pid)),
        "the builder pid file existed before it named the builder's pid: {text:?}"
    );
}

fn fork_stop(env: &[(String, String)]) -> ShRun {
    run_sh(&adapter(), &["fork", "stop"], env)
}

fn cleanup_ownership_fork_stop_fails_when_a_builder_pid_file_is_malformed() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-own-pid-malformed");
    let (fork, state, env) = fork_setup(&root.path);
    start_builder(&root.path, &fork, &state, &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    fs::write(state.join("builder.pid"), "{\"pid\": \n").unwrap();
    let stop = fork_stop(&env);
    assert_ne!(
        stop.code, 0,
        "fork.sh stop reported success with a malformed builder pid file: {}",
        stop.stderr
    );
}

fn cleanup_ownership_fork_stop_fails_when_a_builder_pid_file_is_unreadable() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-own-pid-unreadable");
    let (fork, state, env) = fork_setup(&root.path);
    start_builder(&root.path, &fork, &state, &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let pid_file = state.join("builder.pid");
    fs::set_permissions(&pid_file, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        fs::read(&pid_file).is_err(),
        "the builder pid file is still readable, so the case is not made"
    );
    let stop = fork_stop(&env);
    assert_ne!(
        stop.code, 0,
        "fork.sh stop reported success with an unreadable builder pid file: {}",
        stop.stderr
    );
}

fn cleanup_ownership_fork_stop_does_not_signal_a_process_a_linked_pid_file_names() {
    // slow: teardown may wait up to the 60 s fixture hang guard on a starved host
    let root = TestDir::new("cleanup-own-pid-link");
    let (_fork, state, env) = fork_setup(&root.path);
    let unrelated = spawn_detached(&root.path, &["sleep", "300"], &env);
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let elsewhere = root.path.join("elsewhere.pid");
    fs::write(&elsewhere, format!("{{\"pid\": {unrelated}}}\n")).unwrap();
    symlink(&elsewhere, state.join("builder.pid")).unwrap();
    let stop = fork_stop(&env);
    assert_ne!(
        stop.code, 0,
        "fork.sh stop reported success through a linked builder pid file"
    );
    let stopped = wait_until(1, || !is_alive(unrelated));
    assert!(
        !stopped,
        "a process (pid {unrelated}) that a linked pid file names was stopped"
    );
}

fn cleanup_ownership_fork_stop_with_no_pid_file_has_nothing_to_stop() {
    // This fixture starts no processes and writes no PID records. Missing records need no signal;
    // malformed or unreadable records must instead fail because their identity is unknown.
    let root = TestDir::new("cleanup-own-pid-none");
    let (_fork, _state, env) = fork_setup(&root.path);
    let stop = fork_stop(&env);
    assert_eq!(
        stop.code, 0,
        "fork.sh stop failed with no pid file to read: {}",
        stop.stderr
    );
}

case_table! {
    cleanup_ownership_pre_existing_unmarked_run_folder_is_left_untouched,
    cleanup_ownership_dangling_run_link_is_neither_followed_nor_removed,
    cleanup_ownership_marked_folder_behind_a_linked_parent_is_not_removed,
    cleanup_ownership_run_harness_partial_clone_is_removed_and_fails_the_run,
    cleanup_ownership_language_partial_clone_is_removed_and_fails_the_run,
    cleanup_ownership_a_failed_child_stop_keeps_the_child_repo_and_the_parent_removes_its_own,
    cleanup_ownership_fake_fork_pid_file_is_complete_once_it_exists,
    cleanup_ownership_fork_stop_fails_when_a_builder_pid_file_is_malformed,
    cleanup_ownership_fork_stop_fails_when_a_builder_pid_file_is_unreadable,
    cleanup_ownership_fork_stop_does_not_signal_a_process_a_linked_pid_file_names,
    cleanup_ownership_fork_stop_with_no_pid_file_has_nothing_to_stop,
}
