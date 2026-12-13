//! `render_module_path_text`: `module_path`'s JSON answer (server spec rule 62) as the lines
//! `<program> module-path` prints.

use super::answer_word::answer_word;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. An `unsupported` answer is its words. Otherwise `<file>`,
/// `hash <hash>`, `language <language>` when the answer names one, `module_path <module_path>`, then
/// `crate <crate>` and `parent <parent>` when the answer has those keys, a null hash, module path, crate or parent
/// shown as `none`; then the `not_found` words when present.
pub fn render_module_path_text(answer: &Value) -> String {
    if let Some(words) = answer["unsupported"].as_str() {
        return format!("{words}\n") + &xiu_state_lines(&[], answer);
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
    text + &xiu_state_lines(&[], answer)
}

/// The string `value` holds, or `none` when it holds no string.
fn or_none(value: &Value) -> &str {
    value.as_str().unwrap_or("none")
}
