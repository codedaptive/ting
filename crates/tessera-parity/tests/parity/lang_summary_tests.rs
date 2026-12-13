//! The summary line counts passed, failed and skipped separately.
use crate::lang_outcome::LangOutcome;
use crate::lang_summary::lang_summary;

fn each_kind_is_counted_on_its_own() {
    let outcomes = [
        LangOutcome::Passed,
        LangOutcome::Skipped("no sample".into()),
        LangOutcome::Failed("empty graph".into()),
        LangOutcome::Passed,
        LangOutcome::Skipped("no sample".into()),
    ];
    assert_eq!(
        lang_summary(&outcomes),
        "lang-samples: 2 passed, 1 failed, 2 skipped (5 languages)"
    );
}

fn a_run_with_every_sample_missing_passes_nothing() {
    let outcomes = vec![LangOutcome::Skipped("LANG_TEST_DIR does not exist".into()); 41];
    assert_eq!(
        lang_summary(&outcomes),
        "lang-samples: 0 passed, 0 failed, 41 skipped (41 languages)"
    );
}

fn an_empty_run_counts_nothing() {
    assert_eq!(
        lang_summary(&[]),
        "lang-samples: 0 passed, 0 failed, 0 skipped (0 languages)"
    );
}

case_table! {
    each_kind_is_counted_on_its_own,
    a_run_with_every_sample_missing_passes_nothing,
    an_empty_run_counts_nothing,
}
