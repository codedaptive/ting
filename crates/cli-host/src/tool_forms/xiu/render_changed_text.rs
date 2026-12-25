//! `render_changed_text`: `changed`'s JSON answer as the lines `<program> changed` prints.

use ::tool_support::completeness::state_end_lines;
use serde_json::Value;

pub(crate) fn render_changed_text(answer: &Value) -> String {
    let accepted = answer["accepted"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut text: String = accepted.map(|path| format!("Accepted: {path}\n")).collect();
    for refused in answer["refused"].as_array().into_iter().flatten() {
        let (path, reason) = (refused["path"].as_str(), refused["reason"].as_str());
        text += &format!("Refused: {}: {}\n", path.unwrap_or_default(), reason.unwrap_or_default());
    }
    text += &format!("Changed: {}\n", answer["changed"]);
    text + &state_end_lines(answer)
}
