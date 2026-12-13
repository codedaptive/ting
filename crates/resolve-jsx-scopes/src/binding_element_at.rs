//! `binding_element_at`: whether a name is an element of a pattern that binds it (4fdda779
//! callback-synthesizer.ts:2433-2460).

use crate::binds_pattern::binds_pattern;
use resolve_jsx_syntax::byte_at;
use crate::enclosing_opener::enclosing_opener;
use resolve_jsx_syntax::is_id_char;
use resolve_jsx_syntax::skip_space;
use crate::key_opens_element::key_opens_element;

/// Whether the name `length` bytes long at `at` is an element of a binding pattern — `{ Name }`, `{ ...Name }`,
/// `{ key: Name }`, `[Name]` — followed by the next element, the pattern's end or a default.
pub(crate) fn binding_element_at(code: &str, at: isize, length: isize) -> bool {
    if is_id_char(byte_at(code, at - 1)) || is_id_char(byte_at(code, at + length)) {
        return false;
    }
    let next = skip_space(code, at + length, 1);
    let ends_element = matches!(byte_at(code, next), Some(b',' | b'}' | b']'));
    let default = byte_at(code, next) == Some(b'=') && !matches!(byte_at(code, next + 1), Some(b'=' | b'>'));
    if !ends_element && !default {
        return false;
    }
    let mut prev = skip_space(code, at - 1, -1);
    // A rest element; any other `.` reads a member.
    if byte_at(code, prev) == Some(b'.') {
        if byte_at(code, prev - 1) != Some(b'.') || byte_at(code, prev - 2) != Some(b'.') {
            return false;
        }
        prev = skip_space(code, prev - 3, -1);
    }
    let opener = match byte_at(code, prev) {
        Some(b',') => enclosing_opener(code, prev - 1),
        // A rename's target: its key opens an element of an object pattern.
        Some(b':') => {
            let opener = enclosing_opener(code, prev - 1);
            if !key_opens_element(code, prev) || byte_at(code, opener) != Some(b'{') {
                return false;
            }
            opener
        }
        _ => prev,
    };
    matches!(byte_at(code, opener), Some(b'{' | b'[')) && binds_pattern(code, opener, 0)
}
