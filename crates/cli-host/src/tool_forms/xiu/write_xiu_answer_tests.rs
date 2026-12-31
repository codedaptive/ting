// codechi:test rit
use super::write_xiu_answer::write_xiu_answer;
use server_core::protocol::{ToolContent, ToolResult};
use serde_json::Value;
use tool_support::folder::PARTIAL_INDEX_SIGN;

/// A renderer that shows it ran and what it read.
fn render(answer: &Value) -> String {
    format!("rendered {}\n", answer["n"])
}

fn write(parts: &[&str], json: bool, is_error: bool) -> (i32, String, String) {
    let content = parts.iter().map(|text| ToolContent { kind: "text".into(), text: (*text).into() }).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = write_xiu_answer(&ToolResult { content, is_error, ..Default::default() }, json, &render, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_write_xiu_answer() {
    let sign = PARTIAL_INDEX_SIGN;
    let rows: [(&[&str], bool, bool, (i32, String, String)); 10] = [
        (&[r#"{"n":1}"#], true, false, (0, "{\"n\":1}\n".into(), "".into())),
        (&["{\"n\":1}\n"], true, false, (0, "{\"n\":1}\n".into(), "".into())),
        (&[r#"{"n":1}"#], false, false, (0, "rendered 1\n".into(), "".into())),
        (&["No builder runs."], false, false, (0, "No builder runs.\n".into(), "".into())),
        (&["No builder runs."], true, false, (0, "No builder runs.\n".into(), "".into())),
        (&["paths must be given"], false, true, (1, "".into(), "paths must be given\n".into())),
        (&["✗ bad"], true, false, (1, "".into(), "✗ bad\n".into())),
        (&[r#"{"n":2}"#, sign], true, false, (0, "{\"n\":2}\n".into(), format!("{sign}\n"))),
        (&[r#"{"n":2}"#, sign], false, false, (0, format!("rendered 2\n\n{sign}\n"), "".into())),
        (&["✗ bad", sign], false, false, (1, "".into(), "✗ bad\n".into())),
    ];
    for (parts, json, is_error, want) in rows {
        assert_eq!(write(parts, json, is_error), want, "{parts:?} json {json} error {is_error}");
    }
}
