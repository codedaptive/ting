//! The correct-answer checker on hand-made answer sets: pass, wrong target, missing symbol, no answer, no JSON, and `mcp-text` rows.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::check_correct_answers::check_correct_answers;
use crate::correct_answer::CorrectAnswer;
use crate::correct_failure::CorrectFailure;

const CALLEES: &str = r#"{
  "symbol": "highlight",
  "targets": [{"name": "highlight", "filePath": "Sources/Splash/SyntaxHighlighter.swift", "startLine": 30}],
  "callees": [
    {"name": "tokenize", "kind": "method", "filePath": "Sources/Splash/Tokenizer.swift", "startLine": 12, "updatedAt":<N>}
  ]
}
--- exit 0 ---
"#;

const SEARCH: &str = r#"[{"node": {"name": "Grammar", "kind": "interface","filePath": "Sources/Splash/Grammar.swift", "startLine": 10}, "score": 9.5}]
--- exit 0 ---
"#;

fn set() -> AnswerSet {
    [
        (AnswerKey::new("callees", "highlight"), CALLEES),
        (AnswerKey::new("search", "grammar"), SEARCH),
    ]
    .into_iter()
    .map(|(k, t)| (k, t.to_string()))
    .collect()
}

fn entry(id: &str, answer: (&str, &str), under: &str, pairs: &[(&str, &str)]) -> CorrectAnswer {
    CorrectAnswer {
        id: id.into(),
        answer: AnswerKey::new(answer.0, answer.1),
        under: under.into(),
        fields: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

fn call(file: &str, line: &str) -> CorrectAnswer {
    entry(
        "call",
        ("callees", "highlight"),
        "callees",
        &[
            ("name", "tokenize"),
            ("filePath", file),
            ("startLine", line),
        ],
    )
}

fn a_call_resolved_to_its_definition_and_an_existing_symbol_pass() {
    let entries = [
        call("Sources/Splash/Tokenizer.swift", "12"),
        entry(
            "sym",
            ("search", "grammar"),
            "node",
            &[("name", "Grammar"), ("kind", "interface")],
        ),
    ];
    assert_eq!(check_correct_answers(&entries, &set()), vec![]);
}

fn a_call_resolved_to_another_target_fails() {
    let entries = [call("Sources/Splash/Other.swift", "12")];
    assert_eq!(
        check_correct_answers(&entries, &set()),
        vec![CorrectFailure::NoMatch {
            id: "call".into(),
            answer: AnswerKey::new("callees", "highlight")
        }]
    );
}

fn the_queried_symbol_itself_does_not_count_as_its_callee() {
    let entries = [entry(
        "self",
        ("callees", "highlight"),
        "callees",
        &[("name", "highlight")],
    )];
    assert_eq!(check_correct_answers(&entries, &set()).len(), 1);
}

fn a_missing_symbol_fails() {
    let entries = [entry(
        "sym",
        ("search", "grammar"),
        "node",
        &[("name", "Theme"), ("kind", "struct")],
    )];
    assert_eq!(
        check_correct_answers(&entries, &set()),
        vec![CorrectFailure::NoMatch {
            id: "sym".into(),
            answer: AnswerKey::new("search", "grammar")
        }]
    );
}

fn an_answer_the_set_lacks_fails() {
    let entries = [entry(
        "x",
        ("search", "absent"),
        "*",
        &[("name", "Grammar")],
    )];
    assert_eq!(
        check_correct_answers(&entries, &set()),
        vec![CorrectFailure::NoAnswer {
            id: "x".into(),
            answer: AnswerKey::new("search", "absent")
        }]
    );
}

fn a_text_answer_fails_as_not_json() {
    let mut s = set();
    s.insert(
        AnswerKey::new("search", "text"),
        "Grammar  protocol\n--- exit 0 ---\n".into(),
    );
    let entries = [entry("t", ("search", "text"), "*", &[("name", "Grammar")])];
    assert_eq!(
        check_correct_answers(&entries, &s),
        vec![CorrectFailure::NotJson {
            id: "t".into(),
            answer: AnswerKey::new("search", "text")
        }]
    );
}

fn mcp_text_correct_answer_passes_when_one_entry_carries_all_fields() {
    let mut answers = set();
    answers.insert(
        AnswerKey::new("search", "text"),
        "- Error (struct) - src/parse.rs:21 — via reference\n--- exit 0 ---\n".into(),
    );
    let entries = [entry(
        "text", ("search", "text"), "mcp-text",
        &[("name", "Error"), ("kind", "struct"), ("filePath", "src/parse.rs"), ("line", "21")],
    )];
    assert_eq!(check_correct_answers(&entries, &answers), vec![]);
}

fn mcp_text_wrong_line_is_no_match() {
    let mut answers = set();
    answers.insert(
        AnswerKey::new("search", "text"),
        "- Error (struct) - src/parse.rs:21\n--- exit 0 ---\n".into(),
    );
    let entries = [entry(
        "text", ("search", "text"), "mcp-text",
        &[("name", "Error"), ("filePath", "src/parse.rs"), ("line", "22")],
    )];
    assert_eq!(
        check_correct_answers(&entries, &answers),
        vec![CorrectFailure::NoMatch { id: "text".into(), answer: AnswerKey::new("search", "text") }]
    );
}

fn mcp_text_missing_answer_is_no_answer() {
    let entries = [entry("missing", ("search", "absent"), "mcp-text", &[("name", "Error")])];
    assert_eq!(
        check_correct_answers(&entries, &set()),
        vec![CorrectFailure::NoAnswer { id: "missing".into(), answer: AnswerKey::new("search", "absent") }]
    );
}

fn mcp_text_non_json_without_matching_entries_is_no_match_not_not_json() {
    let mut answers = set();
    answers.insert(AnswerKey::new("search", "text"), "No symbols found.\n--- exit 0 ---\n".into());
    let entries = [entry("text", ("search", "text"), "mcp-text", &[("name", "Error")])];
    assert_eq!(
        check_correct_answers(&entries, &answers),
        vec![CorrectFailure::NoMatch { id: "text".into(), answer: AnswerKey::new("search", "text") }]
    );
}

fn star_matches_any_object_anywhere() {
    let entries = [entry(
        "any",
        ("search", "grammar"),
        "*",
        &[("filePath", "Sources/Splash/Grammar.swift")],
    )];
    assert_eq!(check_correct_answers(&entries, &set()), vec![]);
}

case_table! {
    a_call_resolved_to_its_definition_and_an_existing_symbol_pass,
    a_call_resolved_to_another_target_fails,
    the_queried_symbol_itself_does_not_count_as_its_callee,
    a_missing_symbol_fails,
    an_answer_the_set_lacks_fails,
    a_text_answer_fails_as_not_json,
    mcp_text_correct_answer_passes_when_one_entry_carries_all_fields,
    mcp_text_wrong_line_is_no_match,
    mcp_text_missing_answer_is_no_answer,
    mcp_text_non_json_without_matching_entries_is_no_match_not_not_json,
    star_matches_any_object_anywhere,
}
