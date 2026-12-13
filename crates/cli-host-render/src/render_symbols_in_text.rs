//! `render_symbols_in_text`: `symbols_in`'s JSON answer as the lines `<program> symbols-in` prints.

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `not_found` miss is its words. Otherwise `<file>` and `hash <hash>`,
/// then the `not_indexed` words for a file the index does not cover; else one line per symbol,
/// `<start>-<end>  <kind> <name>  <id>  bytes <start>-<end>` (lines or bytes left out when absent), or, for a fresh
/// file with none, `No symbols found in the index for <file>`. A stale file is a `Stale:` line.
pub fn render_symbols_in_text(answer: &Value) -> String {
    if let Some(words) = answer["not_found"].as_str() {
        return format!("{words}\n") + &xiu_state_lines(&[], answer);
    }
    let file = answer_word(answer, "file");
    let stale = answer["stale"] == true;
    let symbols = answer["symbols"].as_array().map_or(&[][..], Vec::as_slice);
    let mut text = format!("{file}\nhash {}\n", answer_word(answer, "hash"));
    if let Some(words) = answer["not_indexed"].as_str() {
        text += &format!("{words}\n");
    } else if symbols.is_empty() && !stale {
        text += &format!("No symbols found in the index for {file}\n");
    }
    for symbol in symbols {
        let lines = answer_span(symbol, "start_line", "end_line").map_or(String::new(), |lines| format!("{lines}  "));
        let bytes =
            answer_span(symbol, "start_byte", "end_byte").map_or(String::new(), |bytes| format!("  bytes {bytes}"));
        let (kind, name, id) = (answer_word(symbol, "kind"), answer_word(symbol, "name"), answer_word(symbol, "id"));
        text += &format!("{lines}{kind} {name}  {id}{bytes}\n");
    }
    let stale_files = if stale { vec![file.to_string()] } else { Vec::new() };
    text + &xiu_state_lines(&stale_files, answer)
}
