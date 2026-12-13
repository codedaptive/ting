//! `skip_quoted`: step past a quoted literal.

use super::byte_at::byte_at;

/// Given `i` at an opening `quote`, the index after the closing one. A backslash skips the next byte; when
/// `stop_at_newline` a newline ends the literal unterminated (the scan stops there). Runs to the end when unclosed.
pub(super) fn skip_quoted(src: &[u8], mut i: usize, quote: u8, stop_at_newline: bool) -> usize {
    let n = src.len();
    i += 1;
    while i < n && src[i] != quote {
        if src[i] == b'\\' && i + 1 < n {
            i += 2;
            continue;
        }
        if stop_at_newline && src[i] == b'\n' {
            break;
        }
        i += 1;
    }
    if byte_at(src, i) == quote {
        i += 1;
    }
    i
}
