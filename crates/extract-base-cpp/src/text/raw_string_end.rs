//! `raw_string_end`: past a C++ raw string (`R"x(…)x"`), as the fork's two scanners skip one.

use ::source_files::js::index_of;

/// Past the raw string whose `"` is at `quote` (its prefix already read), or None when what follows is no raw
/// string: no `(` after the quote, or a delimiter (the units between the quote and the `(`) that `delimiter_ok`
/// refuses on the `view`. A raw string never closed runs to the end of the text. The closing `)delimiter"` is
/// looked for in `units`, so a delimiter with non-ASCII units matches only itself.
pub fn raw_string_end(units: &[u16], view: &[u8], quote: usize, delimiter_ok: fn(&[u8]) -> bool) -> Option<usize> {
    let paren = index_of(view, b"(", quote + 1)?;
    if !delimiter_ok(&view[quote + 1..paren]) {
        return None;
    }
    let delimiter = &units[quote + 1..paren];
    let mut close = vec![u16::from(b')')];
    close.extend_from_slice(delimiter);
    close.push(u16::from(b'"'));
    Some(index_of(units, &close, paren + 1).map_or(units.len(), |end| end + delimiter.len() + 2))
}
