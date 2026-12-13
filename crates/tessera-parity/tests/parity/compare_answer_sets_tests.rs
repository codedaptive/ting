//! The comparer on hand-made answer sets: identical, one differing, missing on either side, extra.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::difference::Difference;

fn set(entries: &[(&str, &str, &str)]) -> AnswerSet {
    entries
        .iter()
        .map(|(tool, query, text)| (AnswerKey::new(tool, query), text.to_string()))
        .collect()
}

fn base() -> AnswerSet {
    set(&[
        (
            "query",
            "memory-store",
            "enum CodexMemoryStore\n  a.swift:110\n",
        ),
        (
            "callers",
            "insert-entry",
            "insertEntry\n  calls <- seedRow\n",
        ),
        ("status", "text", "Files: 2,853\n"),
    ])
}

fn identical_sets_have_no_difference() {
    assert_eq!(
        compare_answer_sets(&base(), &base()),
        Vec::<Difference>::new()
    );
}

fn one_differing_answer_is_reported_at_its_first_differing_line() {
    let mut right = base();
    right.insert(
        AnswerKey::new("callers", "insert-entry"),
        "insertEntry\n  calls <- other\n".into(),
    );
    assert_eq!(
        compare_answer_sets(&base(), &right),
        vec![Difference::Differs {
            key: AnswerKey::new("callers", "insert-entry"),
            line: 2,
            left: "  calls <- seedRow".into(),
            right: "  calls <- other".into(),
        }]
    );
}

fn an_answer_cut_short_differs_at_the_first_line_one_side_lacks() {
    let mut right = base();
    right.insert(
        AnswerKey::new("callers", "insert-entry"),
        "insertEntry\n".into(),
    );
    let got = compare_answer_sets(&base(), &right);
    assert_eq!(
        got,
        vec![Difference::Differs {
            key: AnswerKey::new("callers", "insert-entry"),
            line: 2,
            left: "  calls <- seedRow".into(),
            right: String::new(),
        }]
    );
}

fn an_answer_missing_on_the_right_is_reported() {
    let mut right = base();
    right.remove(&AnswerKey::new("status", "text"));
    assert_eq!(
        compare_answer_sets(&base(), &right),
        vec![Difference::MissingRight {
            key: AnswerKey::new("status", "text")
        }]
    );
}

fn an_answer_missing_on_the_left_is_reported() {
    let mut left = base();
    left.remove(&AnswerKey::new("query", "memory-store"));
    assert_eq!(
        compare_answer_sets(&left, &base()),
        vec![Difference::MissingLeft {
            key: AnswerKey::new("query", "memory-store")
        }]
    );
}

fn an_extra_tool_on_one_side_is_reported_per_query_in_key_order() {
    let mut right = base();
    right.insert(AnswerKey::new("zeta", "b"), "x\n".into());
    right.insert(AnswerKey::new("zeta", "a"), "y\n".into());
    assert_eq!(
        compare_answer_sets(&base(), &right),
        vec![
            Difference::MissingLeft {
                key: AnswerKey::new("zeta", "a")
            },
            Difference::MissingLeft {
                key: AnswerKey::new("zeta", "b")
            },
        ]
    );
}

fn every_difference_comes_back_in_key_order() {
    let mut right = base();
    right.remove(&AnswerKey::new("callers", "insert-entry"));
    right.insert(AnswerKey::new("status", "text"), "Files: 1\n".into());
    right.insert(AnswerKey::new("blast", "base"), "x\n".into());
    let keys: Vec<String> = compare_answer_sets(&base(), &right)
        .iter()
        .map(|d| d.key().to_string())
        .collect();
    assert_eq!(keys, ["blast/base", "callers/insert-entry", "status/text"]);
}

case_table! {
    identical_sets_have_no_difference,
    one_differing_answer_is_reported_at_its_first_differing_line,
    an_answer_cut_short_differs_at_the_first_line_one_side_lacks,
    an_answer_missing_on_the_right_is_reported,
    an_answer_missing_on_the_left_is_reported,
    an_extra_tool_on_one_side_is_reported_per_query_in_key_order,
    every_difference_comes_back_in_key_order,
}
