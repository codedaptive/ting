use super::*;

/// The stop's pre-SIGTERM identity question fails: the stop names the server's pre-SIGTERM stage, and no signal is sent.
#[test]
fn stop_owned_names_the_pre_sigterm_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-pre-term");
    let stop = run_stop(&root.path, Some(3));
    assert_injected_at(&stop, 3, 0, 0);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "pre-SIGTERM");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The stop's pre-SIGKILL identity question fails after TERM was sent: the stop names the server's pre-SIGKILL stage.
#[test]
fn stop_owned_names_the_pre_sigkill_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-pre-kill");
    let stop = run_stop(&root.path, Some(5));
    assert_injected_at(&stop, 5, 1, 0);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "pre-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The stop's post-SIGKILL identity question fails after KILL was sent: the stop names the server's post-SIGKILL stage.
#[test]
fn stop_owned_names_the_post_sigkill_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-post-kill");
    let stop = run_stop(&root.path, Some(6));
    assert_injected_at(&stop, 6, 1, 1);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "post-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The post-signal option, per identity question in call order: T only for a post-TERM or post-KILL observation after
/// the signal call was attempted (and intercepted by the runner). Initial, pre-TERM, pre-KILL and final-builder questions are F.
fn assert_options(stop: &StopRun, want: &str) {
    assert_eq!(
        stop.fact("identity_options"),
        Some(want),
        "the post-signal option reached the identity questions differently"
    );
}

/// Scripted routing: the server's pre-KILL precheck sees it gone, so no KILL is sent, yet its post-KILL observation still
/// runs. That observation must not carry the option. The builder's TERM reaches the intercepted process.kill.
#[test]
fn stop_routes_the_option_only_to_observations_after_a_real_term_or_kill_attempt() {
    let root = TestDir::new("snapshot-assoc-precheck-gone");
    let stop = run_scenario(&root.path, "precheck-gone-no-attempt");
    assert_options(&stop, "F,F,F,T,F,F,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("2"),
        "the TERM count for two real TERM attempts"
    );
    assert_eq!(
        stop.fact("signal_kill"),
        Some("0"),
        "a KILL was sent after a precheck saw the process gone"
    );
    assert_eq!(
        stop.fact("other_signals"),
        Some("0"),
        "a signal other than TERM or KILL was sent"
    );
    assert_eq!(
        stop.fact("kill_targets_synthetic"),
        Some("true"),
        "a kill named a pid that is not synthetic"
    );
}

/// A pre-TERM precheck that sees the server gone sends no TERM, and its post-TERM observation carries no option.
#[test]
fn stop_withholds_the_option_from_a_post_term_observation_that_sent_no_term() {
    let root = TestDir::new("snapshot-assoc-pre-term-gone");
    let stop = run_scenario(&root.path, "precheck-gone-before-term");
    assert_options(&stop, "F,F,F,F,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("1"),
        "only the builder's real TERM may be counted"
    );
    assert_eq!(stop.fact("signal_kill"), Some("0"), "a KILL was sent");
}

/// KILL reaches the intercepted process.kill, and the post-KILL question that fails after it carries the option. The failure stays one
/// bounded line naming that stage, with no secret.
#[test]
fn stop_routes_the_option_to_a_post_kill_question_after_the_kill_attempt() {
    let root = TestDir::new("snapshot-assoc-post-kill-routed");
    let stop = run_scenario(&root.path, "post-kill-after-attempt");
    assert_options(&stop, "F,F,F,T,F,T");
    assert_eq!(stop.fact("signal_kill"), Some("1"), "the KILL attempt");
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "post-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// A scripted ESRCH from the intercepted first TERM still counts as an attempt: its post-TERM observation carries the option.
#[test]
fn stop_counts_a_native_esrch_term_as_an_attempt_for_its_post_observation() {
    let root = TestDir::new("snapshot-assoc-native-esrch-term");
    let stop = run_scenario(&root.path, "native-esrch-term");
    assert_options(&stop, "F,F,F,T,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("2"),
        "the ESRCH TERM was not counted as an attempt"
    );
    assert_eq!(stop.fact("signal_kill"), Some("0"), "a KILL was sent");
}

/// The injected pre-KILL question follows an intercepted TERM attempt, but the pre-KILL question itself carries no option.
#[test]
fn stop_withholds_the_option_from_an_injected_pre_kill_question() {
    let root = TestDir::new("snapshot-assoc-injected-pre-kill-option");
    let stop = run_stop(&root.path, Some(5));
    assert_options(&stop, "F,F,F,T,F");
}

/// The injected post-KILL question follows an intercepted KILL attempt, and it carries the option.
#[test]
fn stop_carries_the_option_on_an_injected_post_kill_question_after_the_kill() {
    let root = TestDir::new("snapshot-assoc-injected-post-kill-option");
    let stop = run_stop(&root.path, Some(6));
    assert_options(&stop, "F,F,F,T,F,T");
}
