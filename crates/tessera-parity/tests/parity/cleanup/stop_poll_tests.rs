//! Post-signal polling in tool/stop_owned.mjs. Inside a post-signal window, and only after a TERM or KILL attempt,
//! a lookup whose final failure is process_snapshot's branded unmatched row is "not yet observed": the stop sleeps up to
//! 40 ms between polls, starting none after the 750 ms window, under one 20 s budget. An owned observation clears the kept error; the end
//! of the post-KILL window rethrows the first error of the last unbroken branded run; budget exhaustion and any other
//! error still end the stop at once; pre-signal checks never get the opt-in, so a branded pre-KILL check fails closed.
//!
//! `fixtures/stop_poll_process_runner.mjs` runs copies of the real stop_owned, process_identity, process_snapshot,
//! stop_budget and safe_path files with mocked OS calls (scripted ps rows and signal-0 answers; TERM and KILL are recorded,
//! never sent) on a logical clock, so these tests do not prove physical process exit. In a full window, 40 ms sleeps put
//! poll starts at 0 through 720 ms: 19 polls. The reported error's identity is its brand tag: the runner numbers each
//! branded error as process_snapshot brands it and
//! records the object stop_owned's top-level catch reads. Darwin-shaped rows restrict this module to macOS.
//!
//! Sequence notation: role letter (s server, b builder) and lookup result; `TERM:s` and `KILL:s` are recorded signals;
//! `x*n` is n adjacent repeats. Options per lookup: F none, T post-signal, TU post-signal with `unobservedOnUnmatchedRow`.
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

/// One stop run's printed facts, one `key=value` line each.
struct PollRun {
    stdout: String,
}

impl PollRun {
    fn get(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.stdout
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }

    /// Every listed fact has exactly the expected value.
    fn expect(&self, facts: &[(&str, &str)]) {
        for (key, want) in facts {
            assert_eq!(
                self.get(key),
                Some(*want),
                "fact {key} differs; runner output:\n{}",
                self.stdout
            );
        }
    }

    /// The stop's one failure line names `field=want`.
    fn expect_line_field(&self, field: &str, want: &str) {
        let prefix = format!("{field}=");
        let found = self
            .get("stop_line")
            .unwrap_or("")
            .split_whitespace()
            .find_map(|word| word.strip_prefix(prefix.as_str()));
        assert_eq!(
            found,
            Some(want),
            "the stop line does not name {field}={want}: {:?}",
            self.get("stop_line")
        );
    }
}

fn run_case(label: &str, case: &str) -> PollRun {
    let dir = TestDir::new(label);
    // safe_path refuses linked components, so the root is given without the temp folder's link.
    let root = fs::canonicalize(&dir.path).unwrap();
    for sub in ["tool", "bin", "state", "home"] {
        fs::create_dir_all(root.join(sub)).unwrap();
    }
    let parity = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    for file in [
        "tool/stop_owned.mjs",
        "tool/process_identity.mjs",
        "tool/process_snapshot.mjs",
        "tool/stop_budget.mjs",
        "bin/safe_path.mjs",
    ] {
        fs::copy(parity.join(file), root.join(file)).unwrap();
    }
    let output = Command::new("node")
        .arg(parity.join("cleanup/fixtures/stop_poll_process_runner.mjs"))
        .arg(&root)
        .arg(case)
        .output()
        .unwrap_or_else(|error| panic!("could not start node for {case}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("sequence="),
        "the stop poll runner did not finish case {case}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    PollRun { stdout }
}

/// The script was followed exactly: no unplanned ps or probe call, no scripted call left unused inside a lookup, and
/// every scripted lookup ran.
fn assert_script_followed(run: &PollRun) {
    run.expect(&[("unplanned", "0"), ("leftover", "0"), ("steps_unused", "0")]);
}

const PREFIX: &str = "s:owned,b:owned,s:owned,TERM:s";

/// (a) Three post-TERM lookups end on the branded unmatched row and are polled again; the fourth proves exit (ps exit 1,
/// then native ESRCH). The stop succeeds with TERM only; the builder then stops by TERM as usual.
fn stop_poll_tests_post_term_branded_rows_are_polled_until_exit_is_proved() {
    let run = run_case("stop-poll-a", "term-branded-then-exit");
    run.expect(&[
        ("exit_code", "0"),
        ("stop_lines", "0"),
        ("reported_reads", "0"),
        (
            "sequence",
            &format!("{PREFIX},s:unobserved*3,s:gone,b:owned*2,TERM:b,b:gone"),
        ),
        ("options", "F*3,TU*4,F*2,TU"),
        ("sleeps", "40*3"),
        ("observations", "10"),
        ("ps", "17"),
        ("probes", "17"),
        ("term", "2"),
        ("kill", "0"),
        ("branded_created", "6"),
    ]);
    assert_script_followed(&run);
}

/// (b) Branded for the whole post-TERM window (19 polls). The pre-KILL check has no opt-in, so its branded failure
/// throws: the stop fails closed with that error (tag 40, the 20th lookup's attempt-2 error) and sends no KILL.
fn stop_poll_tests_branded_pre_kill_check_fails_closed_without_kill() {
    let run = run_case("stop-poll-b", "term-window-branded-pre-kill-branded");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        ("sequence", &format!("{PREFIX},s:unobserved*19,s:threw")),
        ("options", "F*3,TU*19,F"),
        ("sleeps", "40*19"),
        ("observations", "23"),
        ("ps", "46"),
        ("probes", "62"),
        ("term", "1"),
        ("kill", "0"),
        ("branded_created", "40"),
        ("reported_reads", "1"),
        ("reported_class", "branded"),
        ("reported_tag", "40"),
    ]);
    run.expect_line_field("role", "server");
    run.expect_line_field("phase", "pre-SIGKILL");
    run.expect_line_field("kind", "unreadable-row");
    assert_script_followed(&run);
}

/// (c) TERM is ignored (owned for 19 polls), the pre-KILL check proves the identity, KILL is sent, and every post-KILL
/// lookup is branded to the end of the window. The stop rethrows the run's FIRST error: tag 2, not a later one.
fn stop_poll_tests_post_kill_window_end_rethrows_the_first_branded_error() {
    let run = run_case("stop-poll-c", "kill-window-branded");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        (
            "sequence",
            &format!("{PREFIX},s:owned*20,KILL:s,s:unobserved*19"),
        ),
        ("options", "F*3,TU*19,F,TU*19"),
        ("sleeps", "40*38"),
        ("observations", "42"),
        ("ps", "84"),
        ("probes", "80"),
        ("term", "1"),
        ("kill", "1"),
        ("branded_created", "38"),
        ("reported_reads", "1"),
        ("reported_class", "branded"),
        ("reported_tag", "2"),
    ]);
    run.expect_line_field("role", "server");
    run.expect_line_field("phase", "post-SIGKILL");
    run.expect_line_field("kind", "unreadable-row");
    assert_script_followed(&run);
}

/// (d) Post-KILL: three branded lookups (tags 1-6), one live owned observation, then branded to the window end. The live
/// observation clears the kept error, so the stop reports the first error of the new run: tag 8, not tag 2.
fn stop_poll_tests_live_observation_resets_the_kept_error_to_the_new_run() {
    let run = run_case("stop-poll-d", "kill-run-broken-by-live");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        (
            "sequence",
            &format!("{PREFIX},s:owned*20,KILL:s,s:unobserved*3,s:owned,s:unobserved*15"),
        ),
        ("options", "F*3,TU*19,F,TU*19"),
        ("sleeps", "40*38"),
        ("observations", "42"),
        ("ps", "84"),
        ("probes", "78"),
        ("term", "1"),
        ("kill", "1"),
        ("branded_created", "36"),
        ("reported_reads", "1"),
        ("reported_class", "branded"),
        ("reported_tag", "8"),
    ]);
    run.expect_line_field("phase", "post-SIGKILL");
    run.expect_line_field("kind", "unreadable-row");
    assert_script_followed(&run);
}

/// (e) Guard: a non-branded post-TERM failure (two ps timeouts) ends the stop at once: no poll sleep, no KILL.
fn stop_poll_tests_non_branded_post_signal_error_ends_the_stop_at_once() {
    let run = run_case("stop-poll-e", "term-timeout");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        ("sequence", &format!("{PREFIX},s:threw")),
        ("sleeps", ""),
        ("observations", "4"),
        ("ps", "8"),
        ("probes", "5"),
        ("term", "1"),
        ("kill", "0"),
        ("branded_created", "0"),
        ("reported_reads", "1"),
        ("reported_class", "timeout"),
        ("reported_tag", "none"),
    ]);
    run.expect_line_field("phase", "post-SIGTERM");
    run.expect_line_field("kind", "timeout");
    assert_script_followed(&run);
}

/// (f) Two branded post-TERM lookups are polled; the third's attempt-2 native probe moves the logical clock past the
/// 20 s budget. The budget error wins over the branded row: kind=deadline, no brand tag, no KILL.
fn stop_poll_tests_budget_exhaustion_during_polling_wins() {
    let run = run_case("stop-poll-f", "term-branded-budget-exhausted");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        ("sequence", &format!("{PREFIX},s:unobserved*2,s:threw")),
        ("options", "F*3,TU*3"),
        ("sleeps", "40*2"),
        ("observations", "6"),
        ("ps", "12"),
        ("probes", "12"),
        ("term", "1"),
        ("kill", "0"),
        ("branded_created", "6"),
        ("reported_reads", "1"),
        ("reported_class", "deadline"),
        ("reported_tag", "none"),
    ]);
    run.expect_line_field("phase", "post-SIGTERM");
    run.expect_line_field("kind", "deadline");
    assert_script_followed(&run);
}

/// (f) at the window end: as (c), but the last post-KILL poll sleep moves the logical clock past the budget. The
/// budget check before the rethrow wins: the stop reports the stop budget's own error (unannotated, kind=generic),
/// not the kept branded error.
fn stop_poll_tests_budget_check_before_the_window_end_rethrow_wins() {
    let run = run_case("stop-poll-f2", "kill-window-budget-exhausted-at-end");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        (
            "sequence",
            &format!("{PREFIX},s:owned*20,KILL:s,s:unobserved*19"),
        ),
        ("sleeps", "40*38"),
        ("observations", "42"),
        ("ps", "84"),
        ("probes", "80"),
        ("term", "1"),
        ("kill", "1"),
        ("reported_reads", "1"),
        ("reported_class", "deadline"),
        ("reported_tag", "none"),
    ]);
    run.expect_line_field("phase", "post-SIGKILL");
    run.expect_line_field("kind", "generic");
    assert_script_followed(&run);
}

/// (g) Guard: the pre-TERM check finds the server gone, so no TERM is attempted and postSignalOwned stays false. The
/// following observation gets no opt-in, and its branded failure ends the stop at once: no polling, no signal.
fn stop_poll_tests_no_polling_or_opt_in_without_a_signal_attempt() {
    let run = run_case("stop-poll-g", "precheck-gone-then-branded");
    run.expect(&[
        ("exit_code", "1"),
        ("stop_lines", "1"),
        ("sequence", "s:owned,b:owned,s:gone,s:threw"),
        ("options", "F*4"),
        ("sleeps", ""),
        ("observations", "4"),
        ("ps", "6"),
        ("probes", "5"),
        ("term", "0"),
        ("kill", "0"),
        ("branded_created", "2"),
        ("reported_reads", "1"),
        ("reported_class", "branded"),
        ("reported_tag", "2"),
    ]);
    run.expect_line_field("phase", "post-SIGTERM");
    run.expect_line_field("kind", "unreadable-row");
    assert_script_followed(&run);
}

case_table! {
    stop_poll_tests_post_term_branded_rows_are_polled_until_exit_is_proved,
    stop_poll_tests_branded_pre_kill_check_fails_closed_without_kill,
    stop_poll_tests_post_kill_window_end_rethrows_the_first_branded_error,
    stop_poll_tests_live_observation_resets_the_kept_error_to_the_new_run,
    stop_poll_tests_non_branded_post_signal_error_ends_the_stop_at_once,
    stop_poll_tests_budget_exhaustion_during_polling_wins,
    stop_poll_tests_budget_check_before_the_window_end_rethrow_wins,
    stop_poll_tests_no_polling_or_opt_in_without_a_signal_attempt,
}
