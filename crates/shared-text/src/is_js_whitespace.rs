//! `is_js_whitespace`: JavaScript's `\s`, which the fork splits every query on.

/// Whether `c` is in JavaScript's `\s` class. Not `char::is_whitespace`: Unicode White_Space has U+0085 (NEL), which
/// `\s` lacks, and lacks U+FEFF (BOM), which `\s` has.
pub fn is_js_whitespace(c: char) -> bool {
    // '\t'..='\r' is tab, line feed, vertical tab, form feed and carriage return.
    matches!(c, '\t'..='\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}')
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
        )
}
