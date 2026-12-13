//! `utf16_column`: a byte offset's 0-based column in UTF-16 code units, the unit the index stores columns in.

/// The 0-based UTF-16 column of `byte` in `text` (a node's start or end byte), on the line `starts` places it on;
/// `starts` is `::kernel::textutil::line_starts(text)`, made once per text. The column is
/// `::kernel::textutil::col16`, as `parse_check`'s error positions take it.
pub fn utf16_column(text: &str, starts: &[usize], byte: usize) -> u32 {
    let row = starts.partition_point(|&start| start <= byte) - 1;
    ::kernel::textutil::col16(text, starts, row, byte)
}
