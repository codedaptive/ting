//! `file_filter_note`: the note for a `file` argument that matched no definition.

use crate::file_miss_note_text::file_miss_note_text;

/// The fork's `filterNote`: empty unless the `file` hint matched nothing (`filtered_out`, so every definition was
/// kept), then a blank line and the note saying so, its text from `file_miss_note_text`. When the hint is a path
/// outside a partial folder (`outside`), the note says that instead (`outside_folder_text`, spec rule 3), since "no
/// definition matches" would read as if the file held none.
pub fn file_filter_note(symbol: &str, file: Option<&str>, filtered_out: bool, outside: bool) -> String {
    if !filtered_out {
        return String::new();
    }
    format!("\n\n> **Note:** {}", file_miss_note_text(symbol, file.unwrap_or(""), outside))
}
