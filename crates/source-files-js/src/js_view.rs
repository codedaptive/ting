//! `js_view`: a JavaScript string as one byte per UTF-16 code unit, for scanning and regex matching.

/// The byte a non-ASCII code unit that JavaScript's `\s` matches stands as (U+00A0, U+FEFF, U+2028 and the other
/// Unicode spaces). `is_js_space` and `js_regex`'s `\s` both count byte 0xA0 as whitespace.
const JS_SPACE_BYTE: u8 = 0xA0;

/// The byte every other non-ASCII code unit stands as: no JavaScript class the passes use (`\w`, `\s`, `\d`, `\b`)
/// matches it, and `[^…]` classes do, as they match any non-ASCII unit in JavaScript.
const OTHER_BYTE: u8 = 0xFF;

/// `units` (a JavaScript string's UTF-16 code units) with each unit as one byte: ASCII as itself, a non-ASCII unit as
/// `JS_SPACE_BYTE` or another byte above 0x7F. Index `i` of the view is index `i` of the string, so an offset found
/// on the view is the JavaScript offset, and a pass edits `units` at it.
pub fn js_view(units: &[u16]) -> Vec<u8> {
    units
        .iter()
        .map(|&u| match u {
            0..=0x7F => u as u8,
            0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF => JS_SPACE_BYTE,
            _ => OTHER_BYTE,
        })
        .collect()
}
