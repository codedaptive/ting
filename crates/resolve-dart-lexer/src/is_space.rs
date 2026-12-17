//! `is_space`: one byte of the blanked Dart code read as whitespace.

use shared_text::is_js_whitespace as is_js_space;

/// Whether the byte `b` of the blanked code is whitespace to the fork's `\s` (`dart-local-scope.ts:426`, `434`). The
/// code holds no non-ASCII whitespace (`blank_dart_literals` blanks it to spaces), so only an ASCII byte can be one;
/// a byte of a multi-byte character never is.
pub(crate) fn is_space(b: u8) -> bool {
    b.is_ascii() && is_js_space(char::from(b))
}
