//! `file_filter_note_text`: the bare wording of the note for a `file` argument that matched no definition.

/// The note text alone, with no prefix: `file_miss_note_text` returns it for a `file` hint that is not outside the
/// folder, and `file_filter_note` quotes that, so the wording lives in one place.
pub(super) fn file_filter_note_text(symbol: &str, file: &str) -> String {
    format!("no definition of \"{symbol}\" matches file \"{file}\" — showing all definitions instead.")
}
