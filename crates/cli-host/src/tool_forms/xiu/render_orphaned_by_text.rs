//! `render_orphaned_by_text`: `orphaned_by`'s JSON answer (server spec rule 61) as the lines
//! `<program> orphaned-by` prints.

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::merge_stale_files::merge_stale_files;
use super::xiu_files_text::xiu_files_text;
use ::tool_support::completeness::state_end_lines;
use serde_json::Value;

pub(crate) fn render_orphaned_by_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &state_end_lines(&merge_stale_files(&stale, answer));
    }
    let mut text = String::from("Set:\n");
    for id in answer["ids"].as_array().into_iter().flatten() {
        text += &format!("  {}\n", id.as_str().unwrap_or_default());
    }
    let orphaned = answer["orphaned"].as_array().map_or(&[][..], Vec::as_slice);
    text += if orphaned.is_empty() { "No orphaned symbols found in the index\n" } else { "Orphaned:\n" };
    for entry in orphaned {
        text += &format!(
            "  {}:{}  {} {}  {}\n",
            answer_word(entry, "file"),
            answer_span(entry, "start_line", "end_line").unwrap_or_default(),
            answer_word(entry, "kind"),
            answer_word(entry, "name"),
            answer_word(entry, "id")
        );
    }
    let (files, stale) = xiu_files_text(answer);
    text + &files + &state_end_lines(&merge_stale_files(&stale, answer))
}
