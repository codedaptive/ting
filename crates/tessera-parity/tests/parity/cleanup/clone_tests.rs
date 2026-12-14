//! A clone remains the run's responsibility if checkout fails.
use super::git::git;
use super::{base_env, build_sandbox, commit_tree, run_sh, FORK_COMMIT};
use super::run_harness_tests::harness;
use crate::test_dir::TestDir;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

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

#[test]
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

#[test]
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
