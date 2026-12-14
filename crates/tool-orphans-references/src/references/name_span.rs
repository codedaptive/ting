//! `name_span`: the span of a name written at or after a recorded position on its line (server spec rule 59, "The
//! span").

use super::find_ident::find_ident;
use super::utf16_len::utf16_len;
use shared_text::utf16_prefix;

/// The UTF-16 columns `(col, end_col)`, 0-based, of the first whole-identifier occurrence of `name` in `line` that
/// starts at or after UTF-16 column `from_col`; None when the line holds none there. Positions are in UTF-16 units
/// as the index stores columns (rule 37).
pub fn name_span(line: &str, name: &str, from_col: u32) -> Option<(u32, u32)> {
    let at = find_ident(line, name, utf16_prefix(line, from_col as usize).len())?;
    let col = utf16_len(&line[..at]);
    Some((col, col + utf16_len(name)))
}
