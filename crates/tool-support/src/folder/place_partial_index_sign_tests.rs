// codechi:test zut
use ::server_core::protocol::{ToolContent, ToolResult};
use crate::folder::place_partial_index_sign;

fn answer(texts: &[&str], is_error: bool) -> ToolResult {
    ToolResult {
        content: texts
            .iter()
            .map(|text| ToolContent {
                kind: "text".into(),
                text: (*text).into(),
            })
            .collect(),
        is_error,
        ..Default::default()
    }
}

#[test]
fn place_partial_index_sign_cases() {
    let sign = "> **Partial index:** this folder holds only part of the repository, and its index covers only the folder's paths. Anything outside the folder (callers, dependents, tests, files) is missing from this answer.";
    let mut image = answer(&["Index: a write 1"], false);
    image.content[0].kind = "image".into();
    let mut image_expected = image.clone();
    image_expected.content.push(answer(&[sign], false).content.remove(0));
    let rows = [
        (
            "blank line before the block",
            answer(&["body\n\nIndex: abc write 3"], false),
            true,
            answer(&[&format!("body\n\n{sign}\n\nIndex: abc write 3")], false),
        ),
        (
            "single newline before the block",
            answer(&["Completeness: x\nIndex: a write 1"], false),
            true,
            answer(&[&format!("Completeness: x\n\n{sign}\n\nIndex: a write 1")], false),
        ),
        (
            "above stale and folder",
            answer(&["body\n\nCompleteness: c\nStale: a.rs\nFolder: f1\nIndex: i1 write 2"], false),
            true,
            answer(
                &[&format!(
                    "body\n\nCompleteness: c\n\n{sign}\n\nStale: a.rs\nFolder: f1\nIndex: i1 write 2"
                )],
                false,
            ),
        ),
        (
            "above folder, trailing newline kept",
            answer(&["body\nFolder: f1\nIndex: i1 write 2\nIndex: i2 write 5\n"], false),
            true,
            answer(
                &[&format!("body\n\n{sign}\n\nFolder: f1\nIndex: i1 write 2\nIndex: i2 write 5\n")],
                false,
            ),
        ),
        (
            "no body",
            answer(&["Index: no revision write 0"], false),
            true,
            answer(&[&format!("{sign}\n\nIndex: no revision write 0")], false),
        ),
        (
            "multiple items",
            answer(&["body\nIndex: a write 1", "two"], false),
            true,
            answer(&[&format!("body\n\n{sign}\n\nIndex: a write 1"), "two"], false),
        ),
        (
            "no block",
            answer(&["{\"hits\":[]}"], false),
            true,
            answer(&["{\"hits\":[]}", sign], false),
        ),
        ("non-text", image, true, image_expected),
        (
            "not partial",
            answer(&["Index: a write 1"], false),
            false,
            answer(&["Index: a write 1"], false),
        ),
        (
            "error",
            answer(&["Index: a write 1"], true),
            true,
            answer(&["Index: a write 1"], true),
        ),
        (
            "multiple without index",
            answer(&["one", "two"], false),
            true,
            answer(&["one", "two", sign], false),
        ),
    ];
    for (name, result, partial, expected) in rows {
        assert_eq!(place_partial_index_sign(result, partial), expected, "{name}");
    }
}
