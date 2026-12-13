//! `is_line_start`: where JavaScript's `^` matches under the `m` flag.

/// Whether offset `at` of `view` is a line start for JavaScript's multiline `^`: the start of the text, or right
/// after a `\n` or a `\r` (so also between the two units of a `\r\n`).
pub fn is_line_start(view: &[u8], at: usize) -> bool {
    at == 0 || matches!(view.get(at - 1), Some(b'\n' | b'\r'))
}
