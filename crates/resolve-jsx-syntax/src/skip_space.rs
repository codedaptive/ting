//! `skip_space`: past the spaces of a code walk (4fdda779 callback-synthesizer.ts:2364, 2550-2553).

use crate::byte_at::byte_at;

/// Past the spaces at `at`, walking by `step`. Space is ASCII whitespace here: a non-ASCII space between brackets
/// (the fork's `\s` reads it) ends the walk.
pub fn skip_space(code: &str, mut at: isize, step: isize) -> isize {
    while matches!(byte_at(code, at), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)) {
        at += step;
    }
    at
}
