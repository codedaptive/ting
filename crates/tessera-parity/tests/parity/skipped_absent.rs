//! Keep skips with no answer on either side, in key order with the left reason taking precedence.
use std::collections::BTreeMap;
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;

pub fn skipped_absent(
    left: &AnswerSet,
    right: &AnswerSet,
    left_skips: &BTreeMap<AnswerKey, String>,
    right_skips: &BTreeMap<AnswerKey, String>,
) -> Vec<(AnswerKey, String)> {
    right_skips.iter().chain(left_skips.iter())
        .filter(|(key, _)| !left.contains_key(*key) && !right.contains_key(*key))
        .map(|(key, reason)| (key.clone(), reason.clone()))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .collect()
}
