//! Reading a correct-answer list, and the checked-in lists all reading cleanly.
use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;
use crate::read_correct_answers::read_correct_answers;

fn an_entry_is_read_with_its_pairs() {
    let text = "# c\nsym-grammar\tsearch/correct-grammar\tnode\tname=Grammar\tkind=protocol\n";
    assert_eq!(
        read_correct_answers(text).unwrap(),
        vec![CorrectAnswer {
            id: "sym-grammar".into(),
            answer: AnswerKey::new("search", "correct-grammar"),
            under: "node".into(),
            fields: vec![
                ("name".into(), "Grammar".into()),
                ("kind".into(), "protocol".into())
            ],
        }]
    );
}

fn a_line_without_pairs_is_an_error() {
    assert_eq!(
        read_correct_answers("x\tsearch/a\tnode\n").unwrap_err(),
        "correct answers line 1: want id, tool/query, under, field=value..."
    );
}

fn an_answer_without_a_slash_is_an_error() {
    assert!(read_correct_answers("x\tsearch\tnode\tname=A\n").is_err());
}

fn a_pair_without_equals_is_an_error() {
    assert!(read_correct_answers("x\tsearch/a\tnode\tname\n").is_err());
}

fn the_checked_in_lists_read_and_are_not_empty() {
    crate::cases::check(1, [
        ("swift", include_str!("correct/swift.tsv")),
        ("rust", include_str!("correct/rust.tsv")),
        ("objc", include_str!("correct/objc.tsv")),
    ], |text| {
        let entries = read_correct_answers(text).unwrap();
        assert!(entries.len() >= 4, "{} entries", entries.len());
    });
}

case_table! {
    an_entry_is_read_with_its_pairs,
    a_line_without_pairs_is_an_error,
    an_answer_without_a_slash_is_an_error,
    a_pair_without_equals_is_an_error,
    the_checked_in_lists_read_and_are_not_empty,
}
