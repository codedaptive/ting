//! Only an absent reference answer can be explained by the left skip list.
use std::collections::BTreeMap;
use crate::answer_key::AnswerKey;
use crate::difference::Difference;

pub fn split_left_skipped(diffs: Vec<Difference>, skipped: &BTreeMap<AnswerKey, String>)
    -> (Vec<Difference>, Vec<(AnswerKey, String)>) {
    let mut remaining = Vec::new();
    let mut skips = Vec::new();
    for diff in diffs {
        if let Difference::MissingLeft { key } = &diff {
            if let Some(reason) = skipped.get(key) {
                skips.push((key.clone(), reason.clone()));
                continue;
            }
        }
        remaining.push(diff);
    }
    (remaining, skips)
}
