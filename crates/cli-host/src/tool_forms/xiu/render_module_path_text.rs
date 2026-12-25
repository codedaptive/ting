//! `render_module_path_text`: `module_path`'s JSON answer (server spec rule 62) as the lines
//! `<program> module-path` prints.

use super::answer_word::answer_word;
use ::tool_support::completeness::state_end_lines;
use serde_json::Value;

pub(crate) fn render_module_path_text(answer: &Value) -> String {
    if let Some(words) = answer["unsupported"].as_str() {
        return format!("{words}\n") + &state_end_lines(answer);
    }
    let mut text = format!("{}\nhash {}\n", answer_word(answer, "file"), or_none(&answer["hash"]));
    if let Some(language) = answer["language"].as_str() {
        text += &format!("language {language}\n");
    }
    text += &format!("module_path {}\n", or_none(&answer["module_path"]));
    for key in ["crate", "parent"] {
        if let Some(value) = answer.get(key) {
            text += &format!("{key} {}\n", or_none(value));
        }
    }
    if let Some(words) = answer["not_found"].as_str() {
        text += &format!("{words}\n");
    }
    text + &state_end_lines(answer)
}

/// The string `value` holds, or `none` when it holds no string.
fn or_none(value: &Value) -> &str {
    value.as_str().unwrap_or("none")
}
