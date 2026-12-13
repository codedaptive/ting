use crate::answered_verdict::answered_verdict;
use crate::lang_outcome::LangOutcome;

fn answered_verdict_rows() {
    crate::cases::check(1, [
        ("verdict_no_problems_or_unchecked_passes",
            (0, 0, LangOutcome::Passed)),
        ("verdict_unchecked_without_problems_fails",
            (0, 3, LangOutcome::Failed("correctness not checked".into()))),
        ("verdict_problems_without_unchecked_fails_with_count",
            (2, 0, LangOutcome::Failed("2 problems (listed above)".into()))),
        ("verdict_problems_and_unchecked_reports_both",
            (1, 1, LangOutcome::Failed("1 problems (listed above); correctness not checked".into()))),
    ], |(problems, unchecked, expected)| {
        assert_eq!(answered_verdict(problems, unchecked), expected);
    });
}

case_table! { answered_verdict_rows, }
