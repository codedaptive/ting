//! `file_miss_note_text`: the bare wording of the note for a `file` hint that matched no definition, both branches.

use crate::file_filter_note_text::file_filter_note_text;
use tool_support_folder::outside_folder_text;

/// The note text alone, with no prefix, for a `file` hint that matched no definition: when the hint is a path outside
/// a partial folder (`outside`, spec rule 3), `outside_folder_text` and that every definition is shown instead;
/// otherwise `file_filter_note_text`. `file_filter_note` wraps it as a quoted note, and it is public so other crates can
/// print the same words.
pub fn file_miss_note_text(symbol: &str, file: &str, outside: bool) -> String {
    if outside {
        return format!("{} Showing all definitions of \"{symbol}\" instead.", outside_folder_text(file));
    }
    file_filter_note_text(symbol, file)
}
