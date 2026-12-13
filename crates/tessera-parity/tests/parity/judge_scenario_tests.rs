use crate::judge_scenario::judge_scenario;
use crate::verdict_judgement::VerdictJudgement::{Different, Equal, Missing, NotRun};

fn judge_scenario_rows() {
    crate::cases::check(1, [
        ("u3_judge_equal_verdicts_in_golden_order",
            ("== first\nalpha: yes\n== second\nbeta: no\nalpha: yes\n", "beta: no\nalpha: yes\n", vec![(String::from("alpha"), Equal), (String::from("beta"), Equal), (String::from("alpha"), Equal)])),
        ("u3_judge_reports_both_directions_of_difference",
            ("a: yes\nb: no\n", "a: no\nb: yes\n", vec![
            (String::from("a"), Different { golden: String::from("yes"), side: String::from("no") }),
            (String::from("b"), Different { golden: String::from("no"), side: String::from("yes") }),
        ])),
        ("u3_judge_uses_first_side_line_for_each_label",
            ("a: yes\nb: yes\nc: no\n", "a: no\na: yes\nb: not run: unavailable\nb: yes\nc: no\nc: not run: later\n", vec![
            (String::from("a"), Different { golden: String::from("yes"), side: String::from("no") }),
            (String::from("b"), NotRun(String::from("unavailable"))),
            (String::from("c"), Equal),
        ])),
        ("u3_judge_matches_full_label_and_preserves_colons_in_it",
            ("a: detail: yes\na: no\n", "a: yes\na: detail: yes\n", vec![
            (String::from("a: detail"), Equal),
            (String::from("a"), Different { golden: String::from("no"), side: String::from("yes") }),
        ])),
        ("u3_judge_marks_absent_labels_missing_without_scenario_reason",
            ("present: yes\nabsent: no\n", "present: yes\nextra: yes\nnot run: skipped\n", vec![(String::from("present"), Equal), (String::from("absent"), Missing)])),
        ("u3_judge_scenario_reason_only_applies_to_absent_labels",
            ("present: yes\nskipped: no\nabsent: yes\n", "scenario not run: whole reason\npresent: no\nskipped: not run: individual reason\n", vec![
            (String::from("present"), Different { golden: String::from("yes"), side: String::from("no") }),
            (String::from("skipped"), NotRun(String::from("individual reason"))),
            (String::from("absent"), NotRun(String::from("whole reason"))),
        ])),
        ("u3_judge_ignores_golden_stderr_and_exit_tail at stderr",
            ("kept: yes\n--- stderr ---\nhidden: yes\n", "kept: yes\nhidden: yes\n", vec![(String::from("kept"), Equal)])),
        ("u3_judge_ignores_golden_stderr_and_exit_tail at exit",
            ("kept: no\n--- exit 2 ---\nhidden: yes\n", "kept: no\nhidden: yes\n", vec![(String::from("kept"), Equal)])),
        ("u3_judge_ignores_side_stderr_and_exit_tail at stderr",
            ("a: yes\nb: yes\n", "a: yes\n--- stderr ---\nb: yes\nscenario not run: late\n", vec![(String::from("a"), Equal), (String::from("b"), Missing)])),
        ("u3_judge_ignores_side_stderr_and_exit_tail at exit",
            ("a: yes\n", "--- exit 0 ---\na: yes\nscenario not run: late\n", vec![(String::from("a"), Missing)])),
        ("u3_judge_with_no_golden_verdicts_returns_empty",
            ("== sync\nanswer\nnot run: skipped\n--- exit 0 ---\n", "unexpected: yes\n", vec![])),
        ("u3_judge_builder_queue_scenario_not_run",
            (include_str!("golden/fork/scenarios/builder-queue.txt"), "== index Z\nscenario not run: not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)\n--- exit 0 ---\n",
        vec![
            (String::from("cold build X started"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("X still running when the sync is sent"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("cold build Y ended"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("X ended"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("a sync of Z ran after X started"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("the sync of Z started after X ended"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
            (String::from("the sync of Z ended before Y started"), NotRun(String::from("not served: PARITY_COLD_BUILD_DELAY_MS (no cold-build hold)"))),
        ])),
        ("u3_judge_worktree_copy_bare_skip_does_not_hide_labelled_skip",
            (include_str!("golden/fork/scenarios/worktree-copy.txt"), "wt has an index before the first call: no\nwt has an index after the first call: yes\na copy (seed) of the sibling's index into wt ended ok: yes\na cold build of wt ran: no\n== fresh status call in wt\nnot run: not served: fresh\na catch-up of wt ended ok: not run: not served: fresh\n--- exit 0 ---\n",
        vec![
            (String::from("wt has an index before the first call"), Equal),
            (String::from("wt has an index after the first call"), Equal),
            (String::from("a copy (seed) of the sibling's index into wt ended ok"), Equal),
            (String::from("a cold build of wt ran"), Equal),
            (String::from("a catch-up of wt ended ok"), NotRun(String::from("not served: fresh"))),
        ])),
    ], |(golden, answer, expected)| {
        assert_eq!(judge_scenario(golden, answer), expected);
    });
}

case_table! { judge_scenario_rows, }
