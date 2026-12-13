//! `render_references_text`: `references`' JSON answer (server spec rule 59) as the lines
//! `<program> references` prints.

use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::xiu_files_text::xiu_files_text;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list is `lookup_miss_text`'s lines. Otherwise `<id>`,
/// then `  <file>:<line>:<col>-<end_col>  <kind>` per place, `  unverified` added when its `verified` is false, or
/// `No places found in the index` when there are none; then `xiu_files_text`'s block, whose stale files are `Stale:`
/// lines.
pub fn render_references_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &xiu_state_lines(&stale, answer);
    }
    let mut text = format!("{}\n", answer_word(answer, "id"));
    let places = answer["places"].as_array().map_or(&[][..], Vec::as_slice);
    if places.is_empty() {
        text += "No places found in the index\n";
    }
    for place in places {
        let unverified = if place["verified"] == false { "  unverified" } else { "" };
        text += &format!(
            "  {}:{}:{}-{}  {}{unverified}\n",
            answer_word(place, "file"),
            place["line"],
            place["col"],
            place["end_col"],
            answer_word(place, "kind")
        );
    }
    let (files, stale) = xiu_files_text(answer);
    text + &files + &xiu_state_lines(&stale, answer)
}
