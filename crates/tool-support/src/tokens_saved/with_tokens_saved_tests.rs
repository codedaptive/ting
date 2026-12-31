// codechi:test rit
use std::path::{Path, PathBuf};

use ::server_core::protocol::{ToolContent, ToolResult};
use ::server_core::savings::SavingsSession;

use super::count_tokens_saved_tests::TestSavings;
use super::with_tokens_saved::with_tokens_saved;

const SAVED_ZEROS: &str = "{\n  \"a\": 1,\n  \"saved\": {\n    \"files\": 0,\n    \"baseline_chars\": 0,\n    \"output_chars\": 0,\n    \"baseline_tokens\": 0,\n    \"output_tokens\": 0,\n    \"tokens_saved\": 0,\n    \"percent\": 0\n  }\n}";
// `{"a": 1}` pretty is 12 characters: 3 tokens.
const SAVED_OUTPUT_ONLY: &str = "{\n  \"a\": 1,\n  \"saved\": {\n    \"files\": 0,\n    \"baseline_chars\": 0,\n    \"output_chars\": 12,\n    \"baseline_tokens\": 0,\n    \"output_tokens\": 3,\n    \"tokens_saved\": 0,\n    \"percent\": 0\n  }\n}";

fn result(texts: &[&str]) -> ToolResult {
    ToolResult {
        content: texts.iter().map(|text| ToolContent { kind: "text".into(), text: (*text).into() }).collect(),
        is_error: false,
        ..Default::default()
    }
}

#[test]
fn with_tokens_saved_adds_saved_to_json_objects_and_records_once() {
    let root = Path::new("/project");
    let record = |output_tokens: u64| vec![(PathBuf::from("/project"), "callers".to_string(), output_tokens, 0)];
    // (name, json, session line switch or no session, content, expected content, expected records)
    let rows: [(&str, bool, Option<bool>, Vec<&str>, Vec<&str>, Vec<(PathBuf, String, u64, u64)>); 6] = [
        ("text, no session", false, None, vec!["abc"], vec!["abc"], vec![]),
        ("text, no baseline: no line", false, Some(true), vec!["abcd", "é"], vec!["abcd", "é"], record(1)),
        ("text answer holding a JSON object", false, Some(true), vec!["{\"a\":1}"], vec!["{\"a\":1}"], record(2)),
        ("JSON object, no session", true, None, vec!["{\"a\":1}"], vec![SAVED_ZEROS], vec![]),
        ("JSON object, switch on", true, Some(true), vec!["{\"a\":1}"], vec![SAVED_OUTPUT_ONLY], record(3)),
        ("JSON guidance text", true, Some(true), vec!["Guidance text"], vec!["Guidance text"], record(3)),
    ];
    for (name, json, line_on, content, expected, expected_records) in rows {
        let session = line_on.map(TestSavings::new);
        let answered = with_tokens_saved(
            result(&content),
            root,
            &[],
            "callers",
            json,
            session.as_ref().map(|s| s as &dyn SavingsSession),
        );
        assert_eq!(answered, result(&expected), "{name}");
        assert_eq!(session.map(|s| s.records()).unwrap_or_default(), expected_records, "{name}");
    }
}
