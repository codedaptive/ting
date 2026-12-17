// codechi:test rit
//! Contract tests for the scenario step helpers sourced through bin/lib.sh.
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::test_dir::TestDir;

fn run(script: &str) -> Output {
    let root = TestDir::new("scenario-steps");
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(format!(". \"$PARITY_DIR/bin/lib.sh\"\n{script}"))
        .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
        .env("TMPDIR", &root.path)
        .current_dir(&root.path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Err(e) = child.stdin.take().unwrap().write_all(b"caller input\n") {
        // If the child has already exited when this write runs, it fails with BrokenPipe; no test reads its input.
        assert_eq!(e.kind(), ErrorKind::BrokenPipe, "stdin write: {e}");
    }
    child.wait_with_output().unwrap()
}

fn check(out: Output, code: i32, stdout: &str, stderr: &str) {
    assert_eq!(String::from_utf8_lossy(&out.stdout), stdout, "stdout; stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stderr), stderr, "stderr");
    assert_eq!(out.status.code(), Some(code), "exit status");
}

#[test]
fn answer_passes_streams_and_clears_skip_on_success() {
    check(run(r#"
        STEP_SKIPPED=old
        fake() { echo hello; echo warning >&2; return 0; }
        answer fake
        rc=$?
        printf 'skip=<%s>\n' "$STEP_SKIPPED"
        exit "$rc"
    "#), 0, "hello\nskip=<>\n", "warning\n");
}

#[test]
fn answer_quiet_discards_stdout_but_not_stderr() {
    check(run(r#"
        fake() { echo hello; echo warning >&2; return 0; }
        answer -q fake
    "#), 0, "", "warning\n");
}

#[test]
fn answer_closes_command_stdin() {
    check(run(r#"
        fake() { if read -r line; then echo "read:$line"; else echo eof; fi; }
        answer fake
    "#), 0, "eof\n", "");
}

#[test]
fn answer_skip_uses_last_stderr_line_and_strips_tessera_prefix() {
    check(run(r#"
        fake() { printf 'earlier\ntessera: skipped: not served: checkpoint\n' >&2; return 4; }
        answer fake
        rc=$?
        printf 'skip=<%s>\n' "$STEP_SKIPPED"
        exit "$rc"
    "#), 4, "not run: not served: checkpoint\nskip=<not served: checkpoint>\n", "earlier\ntessera: skipped: not served: checkpoint\n");
}

#[test]
fn answer_skip_strips_fork_prefix_even_when_quiet() {
    check(run(r#"
        fake() { echo hidden; echo 'fork: skipped: R' >&2; return 4; }
        answer -q fake
        rc=$?
        printf 'skip=<%s>\n' "$STEP_SKIPPED"
        exit "$rc"
    "#), 4, "not run: R\nskip=<R>\n", "fork: skipped: R\n");
}

#[test]
fn answer_skip_preserves_unprefixed_reason() {
    check(run(r#"
        fake() { echo 'plain reason' >&2; return 4; }
        answer fake
        rc=$?
        printf 'skip=<%s>\n' "$STEP_SKIPPED"
        exit "$rc"
    "#), 4, "not run: plain reason\nskip=<plain reason>\n", "plain reason\n");
}

#[test]
fn answer_failure_passes_output_and_clears_skip() {
    check(run(r#"
        STEP_SKIPPED=old
        fake() { echo x; echo failure >&2; return 1; }
        answer fake
        rc=$?
        printf 'skip=<%s>\n' "$STEP_SKIPPED"
        exit "$rc"
    "#), 1, "x\nskip=<>\n", "failure\n");
}

#[test]
fn answer_exit_quiet_success_prints_only_exit() {
    check(run(r#"
        fake() { echo hi; return 0; }
        answer_exit -q fake
    "#), 0, "exit 0\n", "");
}

#[test]
fn answer_exit_failure_prints_output_and_exit() {
    check(run(r#"
        fake() { echo x; return 1; }
        answer_exit fake
    "#), 1, "x\nexit 1\n", "");
}

#[test]
fn answer_exit_skip_omits_exit_line() {
    check(run(r#"
        fake() { echo 'fork: skipped: R' >&2; return 4; }
        answer_exit fake
    "#), 4, "not run: R\n", "fork: skipped: R\n");
}

#[test]
fn verdict_consumes_skip_without_running_its_command() {
    check(run(r#"
        fake() { echo 'tessera: skipped: R' >&2; return 4; }
        answer_exit -q fake
        verdict 'a catch-up of wt ended ok' sh -c 'echo should-not-run; exit 1'
        verdict L true
    "#), 0, "not run: R\na catch-up of wt ended ok: not run: R\nL: yes\n", "tessera: skipped: R\n");
}

#[test]
fn verdict_reports_failure_after_successful_answer_and_discards_output() {
    check(run(r#"
        fake() { return 0; }
        answer fake
        verdict L sh -c 'echo hidden; echo hidden >&2; exit 1'
    "#), 0, "L: no\n", "");
}

#[test]
fn verdict_reports_success_and_discards_command_output() {
    check(run(r#"
        fake() { echo hidden; echo hidden >&2; return 0; }
        verdict L fake
    "#), 0, "L: yes\n", "");
}

#[test]
fn index_success_suppresses_tool_output_and_continues() {
    check(run(r#"
        tool() { [ "$#" -eq 2 ] && [ "$1" = index ] && [ "$2" = 'some dir' ] || return 99; echo hidden; echo hidden >&2; return 0; }
        index_or_stop 'some dir'
        echo after
    "#), 0, "exit 0\nafter\n", "");
}

#[test]
fn index_skip_reports_last_reason_and_stops_successfully() {
    check(run(r#"
        tool() { [ "$#" -eq 2 ] && [ "$1" = index ] && [ "$2" = repo ] || return 99; echo hidden; printf 'earlier\ntessera: skipped: R\n' >&2; return 4; }
        index_or_stop repo
        echo after
    "#), 0, "scenario not run: R\n", "");
}

#[test]
fn index_failure_reports_code_and_stops_with_same_code() {
    check(run(r#"
        tool() { [ "$#" -eq 2 ] && [ "$1" = index ] && [ "$2" = repo ] || return 99; echo hidden; echo hidden >&2; return 7; }
        index_or_stop repo
        echo after
    "#), 7, "exit 7\n", "");
}
