use ::source_files::js::{is_js_space, js_view};

/// `text`'s `js_view`: offsets into it are JavaScript string offsets, and ASCII stays ASCII, so a capture of an
/// ASCII-only class reads back as the text it matched.
pub(crate) fn js_view_of(text: &str) -> Vec<u8> {
    js_view(&text.encode_utf16().collect::<Vec<u16>>())
}

/// `text` without the leading and trailing characters JavaScript's `trim` removes.
pub(crate) fn js_trimmed(text: &str) -> &str {
    text.trim_matches(is_js_space_char)
}

/// Whether JavaScript's `\s` (and `trim`) counts `c` as whitespace. A character outside the BMP never is.
pub(crate) fn is_js_space_char(c: char) -> bool {
    let mut units = [0u16; 2];
    match c.encode_utf16(&mut units) {
        [unit] => js_view(&[*unit]).first().is_some_and(|&byte| is_js_space(byte)),
        _ => false,
    }
}

/// cobol.ts's `.replace(/^['"]|['"]$/g, '')`: one quote off each end. The helper lives once in extract-base
/// (`tree_sitter::strip_quotes`), shared with CFML; COBOL reaches it through this name.
pub(crate) use ::extract_base::tree_sitter::strip_quotes;

/// The fork's cap, in UTF-16 units as JavaScript counts a string's length.
const CAP: usize = 120;
const SPACE: u16 = b' ' as u16;
const ELLIPSIS: u16 = 0x2026;

/// `text` with each run of JavaScript whitespace as one space, trimmed; longer than `CAP` units, its first
/// `CAP - 1` units and `…`.
pub(crate) fn collapse(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut flat: Vec<u16> = Vec::with_capacity(units.len());
    for (&unit, byte) in units.iter().zip(js_view(&units)) {
        if !is_js_space(byte) {
            flat.push(unit);
        } else if flat.last() != Some(&SPACE) {
            flat.push(SPACE);
        }
    }
    let start = usize::from(flat.first() == Some(&SPACE));
    let end = if flat.len() > start && flat.last() == Some(&SPACE) { flat.len() - 1 } else { flat.len() };
    let mut flat = flat[start..end].to_vec();
    if flat.len() > CAP {
        flat.truncate(CAP - 1);
        flat.push(ELLIPSIS);
    }
    String::from_utf16_lossy(&flat)
}
