//! `top_level_items`: a list's comma-separated entries (4fdda779 frameworks/react.ts:1489-1511).

use shared_text::trim_js_whitespace as js_trim;
use resolve_framework_object_literal::skip_string;

/// The comma-separated entries of a list's inside, trimmed, nested brackets and strings kept whole, an empty entry
/// kept for each hole (`[, second]` is `["", "second"]`); a trailing comma adds no hole. An unclosed string ends the
/// scan where it opens, the rest going to the last entry.
pub fn top_level_items(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut depth: i64 = 0;
    let mut from = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => match skip_string(text, i) {
                Some(end) => i = end,
                None => break,
            },
            b'{' | b'[' | b'(' => depth += 1,
            b'}' | b']' | b')' => depth -= 1,
            b',' if depth == 0 => {
                out.push(js_trim(&text[from..i]));
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let last = js_trim(&text[from..]);
    if !last.is_empty() {
        out.push(last);
    }
    out
}
