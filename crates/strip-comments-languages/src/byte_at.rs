//! `byte_at`: a byte of the source, NUL past the end.

/// The byte at `i`, or 0 past the end (the fork's `src[i] ?? ''`): no delimiter is 0, so a scan ends cleanly.
pub(super) fn byte_at(src: &[u8], i: usize) -> u8 {
    src.get(i).copied().unwrap_or(0)
}
