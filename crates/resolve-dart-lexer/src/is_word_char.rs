//! `is_word_char`: the fork's `[\w$]`.

/// Whether `b` is a Dart identifier character, the fork's `[\w$]` (`dart-local-scope.ts:98`, `428`): an ASCII letter
/// or digit, `_` or `$`. JavaScript's `\w` is ASCII-only, so no byte of a non-ASCII character is one.
pub fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}
