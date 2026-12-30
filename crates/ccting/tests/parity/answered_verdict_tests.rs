// codechi:test zit
use crate::answered_verdict::answered_verdict;
use crate::lang_outcome::LangOutcome;

#[test]
fn verdict_no_problems_or_unchecked_passes() {
    assert_eq!(answered_verdict(0, 0), LangOutcome::Passed);
}

#[test]
fn verdict_unchecked_without_problems_fails() {
    assert_eq!(
        answered_verdict(0, 3),
        LangOutcome::Failed("correctness not checked".into()),
    );
}

#[test]
fn verdict_problems_without_unchecked_fails_with_count() {
    assert_eq!(
        answered_verdict(2, 0),
        LangOutcome::Failed("2 problems (listed above)".into()),
    );
}

#[test]
fn verdict_problems_and_unchecked_reports_both() {
    assert_eq!(
        answered_verdict(1, 1),
        LangOutcome::Failed("1 problems (listed above); correctness not checked".into()),
    );
}
