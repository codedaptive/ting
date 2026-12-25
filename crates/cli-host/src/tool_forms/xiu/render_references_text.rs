//! `render_references_text`: `references`' JSON answer (server spec rule 59) as the lines
//! `<program> references` prints.

use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::merge_stale_files::merge_stale_files;
use super::xiu_files_text::xiu_files_text;
use ::tool_support::completeness::state_end_lines;
use serde_json::Value;

pub(crate) fn render_references_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &state_end_lines(&merge_stale_files(&stale, answer));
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
    text + &files + &state_end_lines(&merge_stale_files(&stale, answer))
}
