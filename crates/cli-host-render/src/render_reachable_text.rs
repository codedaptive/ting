//! `render_reachable_text`: `reachable`'s JSON answer (server spec rule 60) as the lines
//! `<program> reachable` prints.

use super::answer_word::answer_word;
use super::lookup_miss_text::lookup_miss_text;
use super::xiu_files_text::xiu_files_text;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list is `lookup_miss_text`'s lines. Otherwise `<id>`,
/// `reached: <true|false>` and `from_outside: <true|false>`, then `  <file>:<line>  <kind>  <id>` per `by` entry
/// (`file level` for a null id), or `No uses found in the index` when there are none; then `xiu_files_text`'s block,
/// whose stale files are `Stale:` lines.
pub fn render_reachable_text(answer: &Value) -> String {
    if let Some((text, stale)) = lookup_miss_text(answer) {
        return text + &xiu_state_lines(&stale, answer);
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
    text + &files + &xiu_state_lines(&stale, answer)
}
