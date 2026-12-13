//! `skip_line`: the end of a line comment.

/// The index of the newline at or after `i` (or the end): a line comment runs up to it.
pub(super) fn skip_line(src: &[u8], mut i: usize) -> usize {
    while i < src.len() && src[i] != b'\n' {
        i += 1;
    }
    i
}
