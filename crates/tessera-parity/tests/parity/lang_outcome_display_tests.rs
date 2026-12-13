//! A language outcome's report words.
use crate::lang_outcome::LangOutcome;

fn each_outcome_reads_as_its_kind_word() {
    assert_eq!(LangOutcome::Passed.to_string(), "PASSED");
    assert_eq!(
        LangOutcome::Failed("empty graph".into()).to_string(),
        "FAILED: empty graph"
    );
    assert_eq!(
        LangOutcome::Skipped("no sample".into()).to_string(),
        "SKIPPED: no sample"
    );
}

case_table! {
    each_outcome_reads_as_its_kind_word,
}
