//! `blank_range`: replace a stretch with spaces, keeping its newlines.

/// Blank `start..end` of `buf` (every byte but `\n` becomes a space), so offsets and line numbers stay valid.
pub(super) fn blank_range(buf: &mut [u8], start: usize, end: usize) {
    let end = end.min(buf.len());
    for b in buf.iter_mut().take(end).skip(start) {
        if *b != b'\n' {
            *b = b' ';
        }
    }
}
