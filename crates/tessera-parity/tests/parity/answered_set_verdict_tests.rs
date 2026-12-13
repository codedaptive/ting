use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::answered_set_verdict::answered_set_verdict;
use crate::correct_answer::CorrectAnswer;
use crate::lang_outcome::LangOutcome;

fn all_forms_skipped() -> (Vec<CorrectAnswer>, BTreeMap<AnswerKey, String>) {
    let entry = |query, under: &str| CorrectAnswer {
        id: "fact".into(),
        answer: AnswerKey::new("node", query),
        under: under.into(),
        fields: vec![("name".into(), "fact".into())],
    };
    (
        vec![entry("json", "nodes"), entry("text", "mcp-text")],
        BTreeMap::from([
            (AnswerKey::new("node", "json"), "no json".into()),
            (AnswerKey::new("node", "text"), "no text".into()),
        ]),
    )
}

fn set_verdict_all_forms_skipped_fails_as_correctness_not_checked() {
    assert_eq!(
        answered_set_verdict("lang", Some(all_forms_skipped()), &AnswerSet::new(), || Ok(0)),
        Ok(LangOutcome::Failed("correctness not checked".into())),
    );
}

fn set_verdict_all_forms_skipped_and_two_differences_reports_both() {
    assert_eq!(
        answered_set_verdict("lang", Some(all_forms_skipped()), &AnswerSet::new(), || Ok(2)),
        Ok(LangOutcome::Failed(
            "2 problems (listed above); correctness not checked".into(),
        )),
    );
}

fn set_verdict_no_correct_entries_or_differences_passes() {
    assert_eq!(
        answered_set_verdict("lang", None, &AnswerSet::new(), || Ok(0)),
        Ok(LangOutcome::Passed),
    );
}

fn set_verdict_comparison_error_is_returned() {
    assert_eq!(
        answered_set_verdict("lang", None, &AnswerSet::new(), || Err("boom".into())),
        Err("boom".into()),
    );
}

case_table! {
    set_verdict_all_forms_skipped_fails_as_correctness_not_checked,
    set_verdict_all_forms_skipped_and_two_differences_reports_both,
    set_verdict_no_correct_entries_or_differences_passes,
    set_verdict_comparison_error_is_returned,
}
