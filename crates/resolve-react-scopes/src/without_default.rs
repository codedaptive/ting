//! `without_default`: a pattern item without its default (4fdda779 frameworks/react.ts:1907). The fork's pattern
//! uses a look-ahead, so it is read by hand.

use shared_text::is_js_whitespace as is_js_space;

/// `item` without its default: the fork's `item.replace(/\s*=(?![=>])[\s\S]*$/, '')`, cut at the blanks before the
/// first `=` that starts no `==` or `=>`.
pub(crate) fn without_default(item: &str) -> &str {
    let b = item.as_bytes();
    let Some(eq) = (0..b.len()).find(|&e| b[e] == b'=' && !matches!(b.get(e + 1), Some(b'=' | b'>'))) else {
        return item;
    };
    item[..eq].trim_end_matches(is_js_space)
}
