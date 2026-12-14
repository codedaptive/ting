use super::*;

/// (e) Guard: a non-branded post-TERM failure (two ps timeouts) ends the stop at once: no poll sleep, no KILL.
#[test]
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
#[test]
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
#[test]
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
#[test]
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
