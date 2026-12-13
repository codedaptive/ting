//! `render_orphaned_by_text`: `orphaned_by`'s JSON answer (server spec rule 61) as the lines
//! `<program> orphaned-by` prints.

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::xiu_files_text::xiu_files_text;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list is `lookup_miss_text`'s lines. Otherwise `Set:`
/// and `  <id>` per `ids` entry, then `Orphaned:` and `  <file>:<start_line>-<end_line>  <kind> <name>  <id>` per
/// orphaned symbol, or `No orphaned symbols found in the index` in their place when there are none; then
/// `xiu_files_text`'s block, whose stale files are `Stale:` lines.
pub fn render_orphaned_by_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &xiu_state_lines(&stale, answer);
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
    text + &files + &xiu_state_lines(&stale, answer)
}
