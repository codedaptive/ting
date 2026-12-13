//! `render_symbol_text`: `symbol`'s JSON answer as the lines `<program> symbol` prints.

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list is `lookup_miss_text`'s lines. Otherwise one
/// symbol (an object with a `name`) is `<id>`, `<kind> <name>  <file>:<start>-<end>  bytes <start>-<end>` and
/// `hash <hash>`, then a blank line and its source as the file's lines when it has one; an id the index does not
/// cover is `<id>`, `<file>: <not_indexed>` and `hash <hash>`; a stale id with nothing positional is `<id>` and
/// `hash <hash>`. A place or byte span is left out when the answer has none. A stale symbol's or candidate's file is
/// a `Stale:` line.
pub fn render_symbol_text(answer: &Value) -> String {
    let (body, mut stale) = lookup_miss_text(answer).unwrap_or_else(|| (symbol_text(answer), Vec::new()));
    if answer["stale"] == true {
        stale.push(answer_word(answer, "file").to_string());
    }
    body + &xiu_state_lines(&stale, answer)
}

fn symbol_text(answer: &Value) -> String {
    let (id, file, hash) = (answer_word(answer, "id"), answer_word(answer, "file"), answer_word(answer, "hash"));
    if let Some(words) = answer["not_indexed"].as_str() {
        return format!("{id}\n{file}: {words}\nhash {hash}\n");
    }
    if answer.get("name").is_none() {
        return format!("{id}\nhash {hash}\n");
    }
    let place =
        answer_span(answer, "start_line", "end_line").map_or(String::new(), |lines| format!("  {file}:{lines}"));
    let bytes = answer_span(answer, "start_byte", "end_byte").map_or(String::new(), |bytes| format!("  bytes {bytes}"));
    let (kind, name) = (answer_word(answer, "kind"), answer_word(answer, "name"));
    let mut text = format!("{id}\n{kind} {name}{place}{bytes}\nhash {hash}\n");
    if let Some(source) = answer["source"].as_str() {
        text += "\n";
        text += source;
        if !source.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}
