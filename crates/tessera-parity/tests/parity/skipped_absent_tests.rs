//! Skips absent from both answer sets remain visible once, with left reason precedence.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::skipped_absent::skipped_absent;

fn listed(rows: &[(&str, &str, &str)]) -> BTreeMap<AnswerKey, String> {
    rows.iter().map(|(t, q, r)| (AnswerKey::new(t, q), r.to_string())).collect()
}

fn skipped_absent_uses_the_right_reason_when_only_the_right_lists_a_key() {
    let got = skipped_absent(&AnswerSet::new(), &AnswerSet::new(), &listed(&[]), &listed(&[("search", "q", "right")]));
    assert_eq!(got, vec![(AnswerKey::new("search", "q"), "right".into())]);
}

fn skipped_absent_uses_the_left_reason_when_only_the_left_lists_a_key() {
    let got = skipped_absent(&AnswerSet::new(), &AnswerSet::new(), &listed(&[("search", "q", "left")]), &listed(&[]));
    assert_eq!(got, vec![(AnswerKey::new("search", "q"), "left".into())]);
}

fn skipped_absent_uses_the_left_reason_once_when_both_lists_name_a_key() {
    let got = skipped_absent(&AnswerSet::new(), &AnswerSet::new(), &listed(&[("search", "q", "left")]), &listed(&[("search", "q", "right")]));
    assert_eq!(got, vec![(AnswerKey::new("search", "q"), "left".into())]);
}

fn skipped_absent_excludes_keys_answered_by_either_set() {
    let left = [(AnswerKey::new("node", "left"), "answer".into())].into_iter().collect();
    let right = [(AnswerKey::new("node", "right"), "answer".into())].into_iter().collect();
    let skips = listed(&[("node", "left", "reason"), ("node", "right", "reason")]);
    assert!(skipped_absent(&left, &right, &skips, &skips).is_empty());
}

fn skipped_absent_returns_the_union_in_key_order() {
    let got = skipped_absent(
        &AnswerSet::new(), &AnswerSet::new(),
        &listed(&[("z", "1", "z"), ("a", "2", "a2")]),
        &listed(&[("a", "1", "a1"), ("b", "1", "b")]),
    );
    assert_eq!(got, vec![
        (AnswerKey::new("a", "1"), "a1".into()),
        (AnswerKey::new("a", "2"), "a2".into()),
        (AnswerKey::new("b", "1"), "b".into()),
        (AnswerKey::new("z", "1"), "z".into()),
    ]);
}

case_table! {
    skipped_absent_uses_the_right_reason_when_only_the_right_lists_a_key,
    skipped_absent_uses_the_left_reason_when_only_the_left_lists_a_key,
    skipped_absent_uses_the_left_reason_once_when_both_lists_name_a_key,
    skipped_absent_excludes_keys_answered_by_either_set,
    skipped_absent_returns_the_union_in_key_order,
}
