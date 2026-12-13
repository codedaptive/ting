//! build_parity_outcome's core-answer step on hand-made sets: after both skip lists, before the unresolved tags.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::build_parity_outcome::build_parity_outcome;
use crate::difference::Difference;

fn set(entries: &[(&str, &str, &str)]) -> AnswerSet {
    entries.iter().map(|(tool, query, text)| {
        (AnswerKey::new(tool, query), text.to_string())
    }).collect()
}

fn zut_build_parity_outcome_judges_core_answers_after_the_skips_and_before_k28() {
    let left = set(&[
        ("callers", "same", "**Callers (1)**\n- main (function) - m.rs:44\n"),
        ("callers", "short", "- a (f) - a.rs:1\n- b (f) - b.rs:2\n"),
        ("grep", "g", "l\n"),
        ("search", "skip", "x\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
    ]);
    let right = set(&[
        ("callers", "same", "- main (function) - m.rs:44\n"),
        ("callers", "short", "- a (f) - a.rs:1\n"),
        ("grep", "g", "r\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
    ]);
    let right_skips = set(&[("search", "skip", "not served: search")]);
    let outcome = build_parity_outcome(left, right, &[], "corpus", &AnswerSet::new(), &right_skips);

    let differs = |query: &str, line, left: &str, right: &str| Difference::Differs {
        key: AnswerKey::new(if query == "g" { "grep" } else { "callers" }, query), line, left: left.into(), right: right.into(),
    };
    assert_eq!(outcome.differences, vec![
        (differs("short", 2, "- b (f) - b.rs:2", ""), Some("unresolved (unresolved references)")),
    ]);
    assert_eq!(outcome.reported, vec![
        (differs("same", 1, "**Callers (1)**", "- main (function) - m.rs:44"), "same callers entries".to_string()),
        (differs("g", 1, "l", "r"), "not a core answer".to_string()),
    ]);
    assert_eq!(outcome.skipped, vec![(AnswerKey::new("search", "skip"), "not served: search".into())]);
    assert!(outcome.better.is_empty());
}

case_table! {
    zut_build_parity_outcome_judges_core_answers_after_the_skips_and_before_k28,
}
