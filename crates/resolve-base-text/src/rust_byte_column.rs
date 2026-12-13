//! `rust_byte_column`: convert a stored UTF-16 column to a UTF-8 byte offset in a line.

/// The UTF-8 byte boundary corresponding to `column` UTF-16 units in the original, unblanked line. The kernel's
/// nodes/references retain UTF-16 coordinates; only text readers convert them. Blanked strings preserve byte widths,
/// not UTF-16 widths, so converting their text would move positions after non-ASCII literals. Invalid columns clamp
/// to the preceding scalar boundary, or the line end, so malformed/stale coordinates cannot split a UTF-8 character.
/// When the line's bytes up to `column` are ASCII, each char is one byte and one UTF-16 unit, so the answer is
/// `column` clamped to the line end, with no char-by-char walk.
pub fn rust_byte_column(line: &str, column: u32) -> usize {
    let column = column as usize;
    let ascii_end = column.min(line.len());
    if line.as_bytes()[..ascii_end].is_ascii() {
        return ascii_end;
    }
    let mut units = 0;
    for (byte, ch) in line.char_indices() {
        if units + ch.len_utf16() > column {
            return byte;
        }
        units += ch.len_utf16();
    }
    line.len()
}
