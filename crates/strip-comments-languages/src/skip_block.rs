//! `skip_block`: the end of a `/* */` comment.

use super::byte_at::byte_at;

/// Given `i` at `/*`, the index after the closing `*/`, or the end when the comment never closes.
pub(super) fn skip_block(src: &[u8], mut i: usize) -> usize {
    i += 2;
    while i < src.len() && !(src[i] == b'*' && byte_at(src, i + 1) == b'/') {
        i += 1;
    }
    if i < src.len() {
        i += 2;
    }
    i
}
