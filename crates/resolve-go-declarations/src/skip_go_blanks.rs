//! `skip_go_blanks`: the first byte past a run of spaces and tabs.

/// The offset of the first byte at or after `p` that is not a space or a tab (the fork's `[ \t]*`); the text's
/// length when only blanks follow.
pub(crate) fn skip_go_blanks(bytes: &[u8], mut p: usize) -> usize {
    while matches!(bytes.get(p), Some(b' ' | b'\t')) {
        p += 1;
    }
    p
}
