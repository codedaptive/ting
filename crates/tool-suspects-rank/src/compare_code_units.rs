//! `compare_code_units`: JavaScript's string order.

use std::cmp::Ordering;

/// Orders two strings by UTF-16 code units, as the fork's `<` on strings does. Byte order differs past the BMP:
/// `"\u{1F600}"` (surrogates D83D DE00) sorts before `"\u{FF61}"` here.
pub(crate) fn compare_code_units(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
