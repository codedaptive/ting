//! Splitting skipped answers out of a comparison: a MissingRight whose key skipped.tsv lists is skipped with its
//! reason, never a difference; anything else (an unlisted MissingRight, a listed key both sides answer) stays as the
//! comparer found it.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::difference::Difference;
use crate::split_skipped::split_skipped;

fn listed(rows: &[(&str, &str, &str)]) -> BTreeMap<AnswerKey, String> {
    rows.iter()
        .map(|(t, q, r)| (AnswerKey::new(t, q), r.to_string()))
        .collect()
}

fn missing_right(tool: &str, query: &str) -> Difference {
    Difference::MissingRight {
        key: AnswerKey::new(tool, query),
    }
}

fn split_skipped_turns_a_listed_missing_right_into_a_skip_with_its_reason() {
    let (diffs, skipped) = split_skipped(
        vec![missing_right("context", "outbox-insert")],
        &listed(&[("context", "outbox-insert", "not served: context")]),
    );
    assert!(diffs.is_empty(), "a listed skip stayed a difference: {diffs:?}");
    assert_eq!(
        skipped,
        vec![(
            AnswerKey::new("context", "outbox-insert"),
            "not served: context".to_string()
        )]
    );
}

fn split_skipped_keeps_an_unlisted_missing_right_as_a_difference() {
    let (diffs, skipped) = split_skipped(
        vec![missing_right("callers", "insert-entry")],
        &listed(&[("context", "outbox-insert", "not served: context")]),
    );
    assert_eq!(diffs, vec![missing_right("callers", "insert-entry")]);
    assert!(skipped.is_empty());
}

fn split_skipped_keeps_a_listed_key_both_sides_answer_compared() {
    let differs = Difference::Differs {
        key: AnswerKey::new("node", "mcp-client"),
        line: 2,
        left: "a".into(),
        right: "b".into(),
    };
    let missing_left = Difference::MissingLeft {
        key: AnswerKey::new("files", "extra"),
    };
    // node/equal is listed but answered equally on both sides, so the comparer reported nothing for it.
    let (diffs, skipped) = split_skipped(
        vec![differs.clone(), missing_left.clone()],
        &listed(&[
            ("node", "mcp-client", "no MCP form: -j"),
            ("node", "equal", "no MCP form: -j"),
            ("files", "extra", "no MCP form: -j"),
        ]),
    );
    assert_eq!(diffs, vec![differs, missing_left]);
    assert!(
        skipped.is_empty(),
        "an answered key was reported skipped: {skipped:?}"
    );
}

fn split_skipped_keeps_the_order_of_the_differences() {
    let (diffs, skipped) = split_skipped(
        vec![
            missing_right("a", "1"),
            missing_right("b", "2"),
            missing_right("c", "3"),
            missing_right("d", "4"),
        ],
        &listed(&[("c", "3", "r3"), ("a", "1", "r1")]),
    );
    assert_eq!(diffs, vec![missing_right("b", "2"), missing_right("d", "4")]);
    assert_eq!(
        skipped,
        vec![
            (AnswerKey::new("a", "1"), "r1".to_string()),
            (AnswerKey::new("c", "3"), "r3".to_string())
        ]
    );
}

case_table! {
    split_skipped_turns_a_listed_missing_right_into_a_skip_with_its_reason,
    split_skipped_keeps_an_unlisted_missing_right_as_a_difference,
    split_skipped_keeps_a_listed_key_both_sides_answer_compared,
    split_skipped_keeps_the_order_of_the_differences,
}
