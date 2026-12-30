// codechi:test zit
//! Reading a correct-answer list, and the checked-in lists all reading cleanly.
use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;
use crate::read_correct_answers::read_correct_answers;

#[test]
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

#[test]
fn a_line_without_pairs_is_an_error() {
    assert_eq!(
        read_correct_answers("x\tsearch/a\tnode\n").unwrap_err(),
        "correct answers line 1: want id, tool/query, under, field=value..."
    );
}

#[test]
fn an_answer_without_a_slash_is_an_error() {
    assert!(read_correct_answers("x\tsearch\tnode\tname=A\n").is_err());
}

#[test]
fn a_pair_without_equals_is_an_error() {
    assert!(read_correct_answers("x\tsearch/a\tnode\tname\n").is_err());
}

#[test]
fn the_checked_in_lists_read_and_are_not_empty() {
    for lang in ["swift", "rust", "objc"] {
        let path = format!(
            "{}/tests/parity/correct/{lang}.tsv",
            env!("CARGO_MANIFEST_DIR")
        );
        let entries = read_correct_answers(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(entries.len() >= 4, "{path}: {} entries", entries.len());
    }
}
