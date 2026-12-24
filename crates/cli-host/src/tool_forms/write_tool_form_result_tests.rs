// codechi:test rit
use super::write_tool_form_result::write_tool_form_result;
use server_core::protocol::{ToolContent, ToolResult};
use tool_support::folder::PARTIAL_INDEX_SIGN;

fn write(text: &str, is_error: bool) -> (i32, String, String) {
    write_parts(&[text], false, is_error)
}

fn write_parts(parts: &[&str], json: bool, is_error: bool) -> (i32, String, String) {
    let result = ToolResult {
        content: parts
            .iter()
            .map(|text| ToolContent {
                kind: "text".into(),
                text: (*text).into(),
            })
            .collect(),
        is_error,
        ..Default::default()
    };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = write_tool_form_result(&result, json, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn zut_tool_error_goes_to_stderr_with_newline() {
    assert_eq!(write("failure", true), (1, "".into(), "failure\n".into()));
}

#[test]
fn zut_tool_error_with_newline_is_not_doubled() {
    assert_eq!(write("failure\n", true), (1, "".into(), "failure\n".into()));
}

#[test]
fn zut_cross_prefixed_text_is_failure() {
    assert_eq!(write("✗ bad", false), (1, "".into(), "✗ bad\n".into()));
}

#[test]
fn zut_cross_prefixed_text_with_newline_is_not_doubled() {
    assert_eq!(write("✗ bad\n", false), (1, "".into(), "✗ bad\n".into()));
}

#[test]
fn zut_success_goes_to_stdout_unchanged() {
    assert_eq!(write("report\n", false), (0, "report\n".into(), "".into()));
}

#[test]
fn zut_success_without_newline_is_not_modified() {
    assert_eq!(write("report", false), (0, "report".into(), "".into()));
}

#[test]
fn zut_content_texts_are_joined() {
    assert_eq!(
        write_parts(&["first", "second"], false, false),
        (0, "firstsecond".into(), "".into())
    );
}

#[test]
fn zut_signed_result_carries_the_sign_only_on_success() {
    let sign = PARTIAL_INDEX_SIGN;
    let rows: [(&str, bool, (i32, String, String)); 5] = [
        (
            "report\n",
            false,
            (0, format!("report\n\n{sign}\n"), "".into()),
        ),
        (
            "report\nIndex: a write 1\n",
            false,
            (0, format!("report\n\n{sign}\n\nIndex: a write 1\n"), "".into()),
        ),
        (
            "{\"a\": 1}\n",
            true,
            (0, "{\"a\": 1}\n".into(), format!("{sign}\n")),
        ),
        (
            "{\"a\": 1}\n",
            false,
            (0, format!("{{\"a\": 1}}\n\n{sign}\n"), "".into()),
        ),
        ("✗ bad", false, (1, "".into(), "✗ bad\n".into())),
    ];
    for (text, json, want) in rows {
        assert_eq!(
            write_parts(&[text, sign], json, false),
            want,
            "text {text:?} json {json}"
        );
    }
}
