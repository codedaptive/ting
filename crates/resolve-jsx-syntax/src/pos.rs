//! `pos`: a byte offset as a position of the byte-level code walks (4fdda779 callback-synthesizer.ts:2518-2553).
//! Positions are signed because a walk may run to -1, as the fork's do.

/// `at` as a position; a `str` is never longer than `isize::MAX`.
pub fn pos(at: usize) -> isize {
    isize::try_from(at).unwrap_or(isize::MAX)
}
