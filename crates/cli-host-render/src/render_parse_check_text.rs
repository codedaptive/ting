//! `render_parse_check_text`: `parse_check`'s JSON answer as the verdict lines `<program> parse-check`
//! prints after the path.

use serde_json::Value;

/// `parses` when the answer parses; `no check: <unsupported>` when it names why the file has no tree to check;
/// otherwise `does not parse`, then `  <line>:<col>  <message>` per error in the answer's order. No Index: or state
/// lines: parse-check reads no index rows or state, so its answer names none.
pub fn render_parse_check_text(answer: &Value) -> String {
    if answer["parses"] == Value::Bool(true) {
        return "parses\n".to_string();
    }
    if let Some(why) = answer["unsupported"].as_str() {
        return format!("no check: {why}\n");
    }
    let errors = answer["errors"].as_array().into_iter().flatten();
    errors.fold("does not parse\n".to_string(), |text, error| {
        let message = error["message"].as_str().unwrap_or_default();
        text + &format!("  {}:{}  {message}\n", error["line"], error["col"])
    })
}
