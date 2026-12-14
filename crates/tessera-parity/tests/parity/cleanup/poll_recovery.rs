use super::*;

/// (a) Three post-TERM lookups end on the branded unmatched row and are polled again; the fourth proves exit (ps exit 1,
/// then native ESRCH). The stop succeeds with TERM only; the builder then stops by TERM as usual.
#[test]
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
#[test]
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
#[test]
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
#[test]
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
