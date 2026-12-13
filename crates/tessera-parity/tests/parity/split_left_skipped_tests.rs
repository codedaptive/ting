//! A left-side skip explains only a listed MissingLeft, preserving input order.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::difference::Difference;
use crate::split_left_skipped::split_left_skipped;

fn listed(rows: &[(&str, &str, &str)]) -> BTreeMap<AnswerKey, String> {
    rows.iter().map(|(t, q, r)| (AnswerKey::new(t, q), r.to_string())).collect()
}

fn missing_left(tool: &str, query: &str) -> Difference {
    Difference::MissingLeft { key: AnswerKey::new(tool, query) }
}

fn split_left_skipped_turns_a_listed_missing_left_into_a_skip_with_its_reason() {
    let (diffs, skipped) = split_left_skipped(
        vec![missing_left("search", "fresh")],
        &listed(&[("search", "fresh", "no MCP form: -j")]),
    );
    assert!(diffs.is_empty(), "{diffs:?}");
    assert_eq!(skipped, vec![(AnswerKey::new("search", "fresh"), "no MCP form: -j".into())]);
}

fn split_left_skipped_keeps_an_unlisted_missing_left() {
    let diff = missing_left("search", "other");
    let (diffs, skipped) = split_left_skipped(vec![diff.clone()], &listed(&[("search", "fresh", "reason")]));
    assert_eq!(diffs, vec![diff]);
    assert!(skipped.is_empty());
}

fn split_left_skipped_keeps_listed_differs_and_missing_right() {
    let differs = Difference::Differs { key: AnswerKey::new("node", "a"), line: 1, left: "a".into(), right: "b".into() };
    let missing_right = Difference::MissingRight { key: AnswerKey::new("node", "b") };
    let (diffs, skipped) = split_left_skipped(
        vec![differs.clone(), missing_right.clone()],
        &listed(&[("node", "a", "one"), ("node", "b", "two")]),
    );
    assert_eq!(diffs, vec![differs, missing_right]);
    assert!(skipped.is_empty());
}

fn split_left_skipped_keeps_both_output_orders() {
    let (diffs, skipped) = split_left_skipped(
        vec![missing_left("z", "1"), missing_left("b", "2"), missing_left("a", "3"), missing_left("d", "4")],
        &listed(&[("a", "3", "r3"), ("z", "1", "r1")]),
    );
    assert_eq!(diffs, vec![missing_left("b", "2"), missing_left("d", "4")]);
    assert_eq!(skipped, vec![(AnswerKey::new("z", "1"), "r1".into()), (AnswerKey::new("a", "3"), "r3".into())]);
}

case_table! {
    split_left_skipped_turns_a_listed_missing_left_into_a_skip_with_its_reason,
    split_left_skipped_keeps_an_unlisted_missing_left,
    split_left_skipped_keeps_listed_differs_and_missing_right,
    split_left_skipped_keeps_both_output_orders,
}
