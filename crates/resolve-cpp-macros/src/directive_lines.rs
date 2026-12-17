//! `directive_lines`: a C or C++ file's lines with comments removed as far as the preprocessor needs.

use shared_text::is_js_whitespace as is_js_space;
use source_model::cpp::RawStrings;

/// The fork's `directiveLines` (cpp-macro-visibility.ts:168-215): a line inside a block comment is blank, a directive
/// line loses its trailing `//` and its `/* … */` comments, and every other line is kept verbatim (only whether a block
/// comment opens on it is read). C++ raw string literals are masked first (`RawStrings::mask`: their units NUL, line
/// endings kept), so every line, verbatim ones too, comes from the masked text. Lines split at `\n` with an `\r`
/// before it dropped.
pub fn directive_lines(source: &str) -> Vec<String> {
    let units: Vec<u16> = source.encode_utf16().collect();
    let masked = String::from_utf16_lossy(&RawStrings::mask(&units).masked);
    let mut out = Vec::new();
    let mut in_block = false;
    for raw in masked.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let mut text = raw.to_owned();
        if in_block {
            let Some(end) = text.find("*/") else {
                out.push(String::new());
                continue;
            };
            text.replace_range(..end + 2, "");
        }
        let directive = text.trim_start_matches(is_js_space).starts_with('#');
        let cut = cut_comments(&mut text);
        in_block = matches!(cut, Some((_, true)));
        let kept = cut.map_or("", |(at, _)| &text[..at]);
        out.push(match (directive, kept.is_empty()) {
            (false, _) => raw.to_owned(),
            (true, true) => text.clone(),
            (true, false) => kept.to_owned(),
        });
    }
    out
}

/// Replaces each closed `/* … */` in `text` with one space, skipping quoted text, up to the first `//` or unclosed
/// `/*`: where that one starts, and whether it is an unclosed `/*`. Every byte compared is ASCII, so a byte index
/// that lands inside a multi-byte character after a `\` never matches and every slice is at a character boundary.
fn cut_comments(text: &mut String) -> Option<(usize, bool)> {
    let mut quote = None;
    let mut i = 0;
    while let Some(&c) = text.as_bytes().get(i) {
        if let Some(q) = quote {
            if c == b'\\' {
                i += 1;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match (c, text.as_bytes().get(i + 1)) {
            (b'"' | b'\'', _) => quote = Some(c),
            (b'/', Some(b'/')) => return Some((i, false)),
            (b'/', Some(b'*')) => {
                let Some(end) = text[i + 2..].find("*/") else {
                    return Some((i, true));
                };
                text.replace_range(i..i + 2 + end + 2, " ");
                // The space is read next, as the fork's `i--` rereads it.
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}
