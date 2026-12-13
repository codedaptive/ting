//! A correct-answer failure's report line.
use crate::answer_key::AnswerKey;
use crate::correct_failure::CorrectFailure;

fn each_failure_names_its_entry_and_answer() {
    let a = || AnswerKey::new("callees", "x");
    assert_eq!(
        CorrectFailure::NoAnswer {
            id: "c1".into(),
            answer: a()
        }
        .to_string(),
        "NO-ANSWER c1: the set has no callees/x"
    );
    assert_eq!(
        CorrectFailure::NotJson {
            id: "c1".into(),
            answer: a()
        }
        .to_string(),
        "NOT-JSON c1: callees/x holds no JSON"
    );
    assert_eq!(
        CorrectFailure::NoMatch {
            id: "c1".into(),
            answer: a()
        }
        .to_string(),
        "WRONG c1: callees/x does not show it"
    );
}

case_table! {
    each_failure_names_its_entry_and_answer,
}
