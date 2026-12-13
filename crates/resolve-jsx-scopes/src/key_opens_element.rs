//! `key_opens_element`: whether a property key ends at a `:` and opens its element (4fdda779
//! callback-synthesizer.ts:2506-2516).

use resolve_jsx_syntax::byte_at;
use crate::enclosing_opener::enclosing_opener;
use resolve_jsx_syntax::is_id_char;
use resolve_jsx_syntax::pos;
use resolve_jsx_syntax::skip_space;

/// Whether the `:` at `colon` ends a key that opens an object element: `{ key:`, `, 'key':`, `, [key]:`.
pub(crate) fn key_opens_element(code: &str, colon: isize) -> bool {
    let mut k = skip_space(code, colon - 1, -1);
    match byte_at(code, k) {
        Some(b']') => k = enclosing_opener(code, k - 1) - 1,
        Some(quote @ (b'"' | b'\'')) => k = last_index_of(code, quote, k - 1) - 1,
        c if is_id_char(c) => {
            while k >= 0 && is_id_char(byte_at(code, k)) {
                k -= 1;
            }
        }
        _ => return false,
    }
    matches!(byte_at(code, skip_space(code, k, -1)), Some(b'{' | b','))
}

/// JavaScript's `lastIndexOf` of one byte from `from` back (a `from` below 0 reads offset 0 alone); -1 when absent.
fn last_index_of(code: &str, byte: u8, from: isize) -> isize {
    let end = usize::try_from(from.max(0)).map_or(0, |f| f + 1).min(code.len());
    code.as_bytes()[..end]
        .iter()
        .rposition(|&b| b == byte)
        .map_or(-1, pos)
}
