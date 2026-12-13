//! `enclosing_opener`: the bracket a position sits in (4fdda779 callback-synthesizer.ts:2518-2530).

use resolve_jsx_syntax::byte_at;
use crate::pattern_reach::PATTERN_REACH;

/// The `(`, `[` or `{` around `from`, past balanced brackets; -1 when none is within `PATTERN_REACH`.
pub(crate) fn enclosing_opener(code: &str, from: isize) -> isize {
    let mut depth = 0;
    let mut i = from;
    while i >= 0.max(from - PATTERN_REACH) {
        match byte_at(code, i) {
            Some(b')' | b']' | b'}') => depth += 1,
            Some(b'(' | b'[' | b'{') if depth == 0 => return i,
            Some(b'(' | b'[' | b'{') => depth -= 1,
            _ => {}
        }
        i -= 1;
    }
    -1
}
