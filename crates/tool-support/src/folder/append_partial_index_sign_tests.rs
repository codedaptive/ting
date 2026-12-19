// codechi:test rit
use ::server_core::protocol::{ToolContent, ToolResult};

use super::append_partial_index_sign::append_partial_index_sign;

fn item(text: &str) -> ToolContent {
    ToolContent {
        kind: "text".to_string(),
        text: text.to_string(),
    }
}

fn answer(texts: &[&str], is_error: bool) -> ToolResult {
    ToolResult {
        content: texts.iter().map(|text| item(text)).collect(),
        is_error,
        ..Default::default()
    }
}

#[test]
fn append_partial_index_sign_adds_the_sign_last_only_to_a_partial_folders_success() {
    let sign = "> **Partial index:** this folder holds only part of the repository, and its index covers only the folder's paths. Anything outside the folder (callers, dependents, tests, files) is missing from this answer.";
    let rows = [
        (
            "partial ok",
            answer(&["{\"hits\":[]}"], false),
            true,
            answer(&["{\"hits\":[]}", sign], false),
        ),
        (
            "not partial",
            answer(&["answer"], false),
            false,
            answer(&["answer"], false),
        ),
        (
            "partial error",
            answer(&["failed"], true),
            true,
            answer(&["failed"], true),
        ),
        (
            "multi-item",
            answer(&["one", "two"], false),
            true,
            answer(&["one", "two", sign], false),
        ),
    ];
    for (name, result, partial, expected) in rows {
        assert_eq!(
            append_partial_index_sign(result, partial),
            expected,
            "{name}"
        );
    }
}
