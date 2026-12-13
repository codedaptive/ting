//! `skip_space`: the offset past the whitespace at an offset.

/// The first offset at or after `at` that is no space, tab, newline, carriage return, form feed or vertical tab (the
/// fork's `skipSpace`); `code.len()` when only whitespace follows.
pub fn skip_space(code: &[u8], mut at: usize) -> usize {
    while at < code.len() && matches!(code[at], b' ' | b'\n' | b'\r' | b'\t' | 0x0b | 0x0c) {
        at += 1;
    }
    at
}
