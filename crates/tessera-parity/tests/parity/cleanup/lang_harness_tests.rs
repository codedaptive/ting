//! bin/lang-harness.sh from a sandbox, against the fake adapter, with one fixture language whose sample is a tiny local
//! repository at its pinned commit. After proven stop, each language's repo, state and home go and its raw answers stay.
//! A failed index fails the run and removes the repo if stop succeeds. An unproven stop fails the run and keeps the repo,
//! regardless of the query answers; the sandbox's stand-in Rust step judges only the recorded run state.
use std::fs;
use std::path::Path;

use crate::test_dir::TestDir;

use super::{base_env, build_sandbox, commit_tree, run_sh, set_var, ShRun, FORK_COMMIT};

/// The fixture language `fixturelang`: a sample repo under the sandbox's LANG_TEST_DIR, pinned in samples.tsv, with the
/// symbols the queries need, and the fork's build marker. Returns the environment of the run.
fn lang_setup(root: &Path) -> Vec<(String, String)> {
    let corpus = build_sandbox(root, &[]);
    let sample = commit_tree(
        &root.join("lang_test/owner__repo"),
        &[("src/main.fx", "fn fixture() {}\n")],
    );
    fs::write(
        root.join("crates/tessera-parity/tests/parity/samples.tsv"),
        format!("# fixture\nfixturelang\thttps://example.invalid/owner/repo.git\t{sample}\tMIT\t1 file\tfixture\n"),
    )
    .unwrap();
    fs::write(
        root.join("crates/tessera-parity/tests/parity/lang-symbols.tsv"),
        "# fixture\nfixturelang\tfixturelang\tFixType\tfixtureFunc\tsrc/main.fx\tsrc\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("work/fork")).unwrap();
    fs::write(root.join("work/fork/.parity-built"), FORK_COMMIT).unwrap();
    base_env(root, &corpus)
}

fn languages(root: &Path, env: &[(String, String)]) -> ShRun {
    run_sh(
        &root.join("crates/tessera-parity/tests/parity/bin/lang-harness.sh"),
        &["fork", "fixturelang"],
        env,
    )
}

fn cleanup_each_language_repo_is_removed_after_an_answered_run() {
    let root = TestDir::new("cleanup-lang-ok");
    let env = lang_setup(&root.path);
    let out = languages(&root.path, &env);
    assert_eq!(
        out.code, 0,
        "lang-harness failed: {}{}",
        out.stdout, out.stderr
    );
    let lang = root.path.join("work/runs/lang-fork/fixturelang");
    for gone in ["repo", "state", "home"] {
        assert!(
            !lang.join(gone).exists(),
            "{} survived the language run",
            lang.join(gone).display()
        );
    }
    for kept in ["raw/index/build.txt", "subst.tsv"] {
        assert!(
            lang.join(kept).exists(),
            "{} is gone after the language run",
            lang.join(kept).display()
        );
    }
}

fn cleanup_a_failed_index_removes_the_language_repo_and_fails_the_run() {
    let root = TestDir::new("cleanup-lang-index");
    let mut env = lang_setup(&root.path);
    set_var(&mut env, "FAKE_INDEX_FAIL", "1");
    let out = languages(&root.path, &env);
    assert_ne!(out.code, 0, "lang-harness exited 0 after an index failed");
    let repo = root.path.join("work/runs/lang-fork/fixturelang/repo");
    assert!(
        !repo.exists(),
        "the repo of the failed index survived the run"
    );
}

fn cleanup_an_unproven_language_stop_fails_the_run_and_keeps_the_language_repo() {
    let root = TestDir::new("cleanup-lang-stop");
    let mut env = lang_setup(&root.path);
    set_var(&mut env, "FAKE_STOP_FAIL", "1");
    let out = languages(&root.path, &env);
    assert_ne!(
        out.code, 0,
        "lang-harness exited 0 although a language's stop was unproven"
    );
    let repo = root.path.join("work/runs/lang-fork/fixturelang/repo");
    assert!(
        repo.exists(),
        "the repo was removed although the language's stop was unproven"
    );
}

case_table! {
    cleanup_each_language_repo_is_removed_after_an_answered_run,
    cleanup_a_failed_index_removes_the_language_repo_and_fails_the_run,
    cleanup_an_unproven_language_stop_fails_the_run_and_keeps_the_language_repo,
}
