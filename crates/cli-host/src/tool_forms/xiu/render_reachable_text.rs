//! `render_reachable_text`: `reachable`'s JSON answer (server spec rule 60) as the lines
//! `<program> reachable` prints.

use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::merge_stale_files::merge_stale_files;
use super::xiu_files_text::xiu_files_text;
use ::tool_support::completeness::state_end_lines;
use serde_json::Value;

pub(crate) fn render_reachable_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &state_end_lines(&merge_stale_files(&stale, answer));
    }
    let mut text = format!(
        "{}\nreached: {}\nfrom_outside: {}\n",
        answer_word(answer, "id"),
        answer["reached"] == true,
        answer["from_outside"] == true
    );
    let by = answer["by"].as_array().map_or(&[][..], Vec::as_slice);
    if by.is_empty() {
        text += "No uses found in the index\n";
    }
    for entry in by {
        text += &format!(
            "  {}:{}  {}  {}\n",
            answer_word(entry, "file"),
            entry["line"],
            answer_word(entry, "kind"),
            entry["id"].as_str().unwrap_or("file level")
        );
    }
    let (files, stale) = xiu_files_text(answer);
    text + &files + &state_end_lines(&merge_stale_files(&stale, answer))
}
