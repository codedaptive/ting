//! `byte_range`: the byte span in a file's raw disk bytes of a stored line and column range.

/// The byte offsets in `bytes`, a file's raw disk bytes, of a start and an end position given as the index stores
/// them: lines 1-indexed, columns 0-indexed in UTF-16 code units (as the kernel's `col16` emits), lines split at `\n`
/// only (as the kernel's `line_starts`). Line 0 reads as line 1; a line past the last gives `bytes.len()`; a column
/// past the line's end clamps to the end of its content, before its `\n`. The indexed text is
/// `String::from_utf8_lossy` of these bytes, so each invalid UTF-8 run (one `utf8_chunks` invalid slice) counts as
/// one U+FFFD: one UTF-16 unit spanning the run's whole byte length.
pub fn byte_range(
    bytes: &[u8],
    start_line: u32,
    start_col_utf16: u32,
    end_line: u32,
    end_col_utf16: u32,
) -> (usize, usize) {
    (offset(bytes, start_line, start_col_utf16), offset(bytes, end_line, end_col_utf16))
}

/// The start of line `line` plus the bytes of its leading chars (an invalid run counts as one char) whose UTF-16
/// total does not exceed `col`, so a column inside a surrogate pair rounds down and no char or run is split.
fn offset(bytes: &[u8], line: u32, col: u32) -> usize {
    let Some(start) = line_start(bytes, line.max(1)) else {
        return bytes.len();
    };
    let end = bytes[start..].iter().position(|&byte| byte == b'\n').map_or(bytes.len(), |index| start + index);
    let mut units = 0;
    let mut taken = 0;
    for (char_units, char_bytes) in bytes[start..end].utf8_chunks().flat_map(|chunk| {
        let invalid = chunk.invalid();
        chunk
            .valid()
            .chars()
            .map(|ch| (ch.len_utf16(), ch.len_utf8()))
            .chain((!invalid.is_empty()).then_some((1, invalid.len())))
    }) {
        units += char_units;
        if units > col as usize {
            break;
        }
        taken += char_bytes;
    }
    start + taken
}

/// The byte where 1-indexed line `line` starts, or None past the last line.
fn line_start(bytes: &[u8], line: u32) -> Option<usize> {
    if line == 1 {
        return Some(0);
    }
    bytes.iter().enumerate().filter(|&(_, &byte)| byte == b'\n').nth(line as usize - 2).map(|(index, _)| index + 1)
}
