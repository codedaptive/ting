// codechi:test zit
use crate::judge_scenario::judge_scenario;
use crate::verdict_judgement::VerdictJudgement::{Different, Equal, Missing, NotRun};

#[test]
fn u3_judge_equal_verdicts_in_golden_order() {
    assert_eq!(
        judge_scenario(
            "== first\nalpha: yes\n== second\nbeta: no\nalpha: yes\n",
            "beta: no\nalpha: yes\n"
        ),
        vec![("alpha".into(), Equal), ("beta".into(), Equal), ("alpha".into(), Equal)]
    );
}

#[test]
fn u3_judge_reports_both_directions_of_difference() {
    assert_eq!(
        judge_scenario("a: yes\nb: no\n", "a: no\nb: yes\n"),
        vec![
            ("a".into(), Different { golden: "yes".into(), side: "no".into() }),
            ("b".into(), Different { golden: "no".into(), side: "yes".into() }),
        ]
    );
}

#[test]
fn u3_judge_uses_first_side_line_for_each_label() {
    assert_eq!(
        judge_scenario(
            "a: yes\nb: yes\nc: no\n",
            "a: no\na: yes\nb: not run: unavailable\nb: yes\nc: no\nc: not run: later\n"
        ),
        vec![
            ("a".into(), Different { golden: "yes".into(), side: "no".into() }),
            ("b".into(), NotRun("unavailable".into())),
            ("c".into(), Equal),
        ]
    );
}

#[test]
fn u3_judge_matches_full_label_and_preserves_colons_in_it() {
    assert_eq!(
        judge_scenario("a: detail: yes\na: no\n", "a: yes\na: detail: yes\n"),
        vec![
            ("a: detail".into(), Equal),
            ("a".into(), Different { golden: "no".into(), side: "yes".into() }),
        ]
    );
}

#[test]
fn u3_judge_marks_absent_labels_missing_without_scenario_reason() {
    assert_eq!(
        judge_scenario("present: yes\nabsent: no\n", "present: yes\nextra: yes\nnot run: skipped\n"),
        vec![("present".into(), Equal), ("absent".into(), Missing)]
    );
}

#[test]
fn u3_judge_scenario_reason_only_applies_to_absent_labels() {
    assert_eq!(
        judge_scenario(
            "present: yes\nskipped: no\nabsent: yes\n",
            "scenario not run: whole reason\npresent: no\nskipped: not run: individual reason\n"
        ),
        vec![
            ("present".into(), Different { golden: "yes".into(), side: "no".into() }),
            ("skipped".into(), NotRun("individual reason".into())),
            ("absent".into(), NotRun("whole reason".into())),
        ]
    );
}

#[test]
fn u3_judge_ignores_golden_stderr_and_exit_tail() {
    assert_eq!(
        judge_scenario("kept: yes\n--- stderr ---\nhidden: yes\n", "kept: yes\nhidden: yes\n"),
        vec![("kept".into(), Equal)]
    );
    assert_eq!(
        judge_scenario("kept: no\n--- exit 2 ---\nhidden: yes\n", "kept: no\nhidden: yes\n"),
        vec![("kept".into(), Equal)]
    );
}

#[test]
fn u3_judge_ignores_side_stderr_and_exit_tail() {
    assert_eq!(
        judge_scenario("a: yes\nb: yes\n", "a: yes\n--- stderr ---\nb: yes\nscenario not run: late\n"),
        vec![("a".into(), Equal), ("b".into(), Missing)]
    );
    assert_eq!(
        judge_scenario("a: yes\n", "--- exit 0 ---\na: yes\nscenario not run: late\n"),
        vec![("a".into(), Missing)]
    );
}

#[test]
fn u3_judge_with_no_golden_verdicts_returns_empty() {
    assert_eq!(
        judge_scenario("== sync\nanswer\nnot run: skipped\n--- exit 0 ---\n", "unexpected: yes\n"),
        vec![]
    );
}

#[test]
fn u3_judge_builder_queue_scenario_not_run() {
    assert_eq!(
        judge_scenario(
            include_str!("golden/fork/scenarios/builder-queue.txt"),
            "== index Z\nscenario not run: not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)\n--- exit 0 ---\n"
        ),
        vec![
            ("cold build X started".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("X still running when the sync is sent".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("cold build Y ended".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("X ended".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("a sync of Z ran after X started".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("the sync of Z started after X ended".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
            ("the sync of Z ended before Y started".into(), NotRun("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)".into())),
        ]
    );
}

#[test]
fn u3_judge_worktree_copy_bare_skip_does_not_hide_labelled_skip() {
    assert_eq!(
        judge_scenario(
            include_str!("golden/fork/scenarios/worktree-copy.txt"),
            "wt has an index before the first call: no\nwt has an index after the first call: yes\na copy (seed) of the sibling's index into wt ended ok: yes\na cold build of wt ran: no\n== fresh status call in wt\nnot run: not served: fresh\na catch-up of wt ended ok: not run: not served: fresh\n--- exit 0 ---\n"
        ),
        vec![
            ("wt has an index before the first call".into(), Equal),
            ("wt has an index after the first call".into(), Equal),
            ("a copy (seed) of the sibling's index into wt ended ok".into(), Equal),
            ("a cold build of wt ran".into(), Equal),
            ("a catch-up of wt ended ok".into(), NotRun("not served: fresh".into())),
        ]
    );
}
