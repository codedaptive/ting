//! `liquid_position`: the fork's `getLineNumber` and `index - getLineStart(line)`.

use ::source_files::js::line_number;

/// The 1-based line and 0-based column (UTF-16 units) of `index`, given the text's `line_starts`: the line is one
/// more than the `\n`s before `index`, the column its distance from that line's start.
pub(crate) fn liquid_position(starts: &[usize], index: usize) -> (u32, u32) {
    let line = line_number(starts, index);
    let start = starts.get(line as usize - 1).copied().unwrap_or(0);
    (line, u32::try_from(index - start).unwrap_or(u32::MAX))
}
