//! An index's `repo/<index folder>/errors.log` (the files it could not parse; `.ccting` for Tessera, `.codegraph`
//! for the fork) is archived as `<run>/tool-logs/repo-errors.log` before the repo goes (parity-counted-run-hygiene U3,
//! 11239d9a; bin/archive_tool_logs.mjs): with the state's logs beside it and without them, and after a failed index.
//! A repo holding both folders archives each under its folder's name. A state
//! log already named `repo-errors.log` would archive to the same name, so cleanup fails and keeps every resource.
use std::fs;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, run_sh, set_var, ShRun};
use crate::test_dir::TestDir;

/// Bytes an index might leave, with a line without its newline at the end.
const ERRORS: &str = "src/bad.rs: parse failed\nsrc/worse.ts: parse failed";

/// The adapter wrapper: index first writes ERRORS_LOG_TEXT to `<dir>/<folder>/errors.log` for each folder of the
/// space-separated ERRORS_LOG_FOLDERS (and, with
/// ERRORS_LOG_CLASH, a state log named `repo-errors.log`), runs the stand-in's index, and with ERRORS_LOG_NO_STATE
/// removes the state logs the stand-in wrote. Every other verb is the stand-in's.
const WRAPPER: &str = r#"#!/bin/sh
set -u
if [ "$2" = index ]; then
  for f in $ERRORS_LOG_FOLDERS; do
    mkdir -p "$3/$f" && printf '%s' "$ERRORS_LOG_TEXT" >"$3/$f/errors.log" || exit 1
  done
  if [ -n "${ERRORS_LOG_CLASH:-}" ]; then printf 'a state log\n' >"$PARITY_STATE/repo-errors.log" || exit 1; fi
  sh "$0.cleanup" "$@"; code=$?
  if [ -n "${ERRORS_LOG_NO_STATE:-}" ]; then rm -f "$PARITY_STATE/builder.log" "$PARITY_STATE/server.log"; fi
  exit $code
fi
exec sh "$0.cleanup" "$@"
"#;

fn sandbox(root: &Path) -> Vec<(String, String)> {
    let commit = build_sandbox(root, &[]);
    let tool = root.join("crates/tessera-parity/tests/parity/tool/tool.sh");
    fs::rename(&tool, tool.with_extension("sh.cleanup")).unwrap();
    fs::write(&tool, WRAPPER).unwrap();
    let mut env = base_env(root, &commit);
    set_var(&mut env, "ERRORS_LOG_TEXT", ERRORS);
    set_var(&mut env, "ERRORS_LOG_FOLDERS", ".codegraph");
    env
}

fn harness(root: &Path, env: &[(String, String)]) -> ShRun {
    run_sh(&root.join("crates/tessera-parity/tests/parity/bin/run-harness.sh"), &["tessera", "--only-queries"], env)
}

fn archived(run: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(run.join("tool-logs"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn assert_errors_archived(run: &Path) {
    assert_eq!(fs::read_to_string(run.join("tool-logs/repo-errors.log")).unwrap(), ERRORS);
    assert!(!run.join("repo").exists(), "the repo survived the run");
}

fn errors_log_is_archived_beside_the_state_logs_and_the_repo_goes() {
    for (label, folders, logs) in [
        ("errors-log-state", ".codegraph", &["builder.log", "repo-errors.log", "server.log"][..]),
        ("errors-log-ccting", ".ccting", &["builder.log", "repo-errors.log", "server.log"][..]),
        (
            "errors-log-both",
            ".ccting .codegraph",
            &["builder.log", "repo-ccting-errors.log", "repo-codegraph-errors.log", "server.log"][..],
        ),
    ] {
        let root = TestDir::new(label);
        let mut env = sandbox(&root.path);
        set_var(&mut env, "ERRORS_LOG_FOLDERS", folders);
        let out = harness(&root.path, &env);
        assert_eq!(out.code, 0, "{label}: {}{}", out.stdout, out.stderr);
        let run = root.path.join("work/runs/tessera");
        assert_eq!(archived(&run), logs, "{label}");
        for log in logs.iter().filter(|log| log.starts_with("repo-")) {
            assert_eq!(fs::read_to_string(run.join("tool-logs").join(log)).unwrap(), ERRORS, "{label}: {log}");
        }
        assert!(!run.join("repo").exists(), "{label}: the repo survived the run");
    }
}

fn errors_log_is_archived_when_the_state_has_no_logs() {
    let root = TestDir::new("errors-log-alone");
    let mut env = sandbox(&root.path);
    set_var(&mut env, "ERRORS_LOG_NO_STATE", "1");
    let out = harness(&root.path, &env);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let run = root.path.join("work/runs/tessera");
    assert_errors_archived(&run);
    assert_eq!(archived(&run), ["repo-errors.log"]);
}

fn errors_log_is_archived_after_a_failed_index() {
    let root = TestDir::new("errors-log-index-failed");
    let mut env = sandbox(&root.path);
    set_var(&mut env, "FAKE_INDEX_FAIL", "1");
    let out = harness(&root.path, &env);
    assert_ne!(out.code, 0, "run-harness exited 0 after its index failed");
    assert_errors_archived(&root.path.join("work/runs/tessera"));
}

fn a_state_log_named_repo_errors_log_fails_cleanup_and_keeps_everything() {
    let root = TestDir::new("errors-log-clash");
    let mut env = sandbox(&root.path);
    set_var(&mut env, "ERRORS_LOG_CLASH", "1");
    let out = harness(&root.path, &env);
    assert_ne!(out.code, 0, "run-harness exited 0 although two logs share an archive name");
    let run = root.path.join("work/runs/tessera");
    for kept in ["repo", "state", "home", "repo/.codegraph/errors.log", "state/repo-errors.log"] {
        assert!(run.join(kept).exists(), "{kept} was removed although its log could not be archived");
    }
    assert!(!run.join("tool-logs").exists(), "an archive was made: {}", out.stderr);
}

case_table! {
    errors_log_is_archived_beside_the_state_logs_and_the_repo_goes,
    errors_log_is_archived_when_the_state_has_no_logs,
    errors_log_is_archived_after_a_failed_index,
    a_state_log_named_repo_errors_log_fails_cleanup_and_keeps_everything,
}
