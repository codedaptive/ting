//! Incremental UTF-16 columns for `textutil::col16` on long lines.
//!
//! Counting from the line start on every call is quadratic on a minified file
//! (one line of hundreds of KB): the walker asks for a parent's start, its end
//! far to the right, then each child's start back to the left. So each line
//! keeps checkpoints `(byte, utf16 col)` about every `STRIDE` bytes on char
//! boundaries; a call extends them as far as `byte_pos` when they fall short,
//! then takes the nearest one at or before it and counts only the rest: fewer
//! than `STRIDE` bytes per call.
//!
//! The cache is per thread and holds one source at a time, keyed by the
//! addresses and lengths of `src` and `starts` (only compared, never read).
//! `textutil::line_starts` calls `reset`, so a new source in a reused
//! allocation never answers from a stale entry.

use crate::textutil::utf16_len;
use std::cell::RefCell;
use std::collections::HashMap;

/// Spans shorter than this are counted directly; longer ones use checkpoints.
const STRIDE: usize = 512;

type Key = (usize, usize, usize, usize);

#[derive(Default)]
struct Cache {
    key: Key,
    /// Line start byte -> checkpoints, sorted by byte, the first at the start.
    lines: HashMap<usize, Vec<(usize, usize)>>,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// Drop this thread's checkpoints.
pub fn reset() {
    CACHE.with(|c| c.borrow_mut().lines.clear());
}

/// UTF-16 units in `src[ls..byte_pos]`, for `ls < byte_pos`. Panics where the
/// slice would (`byte_pos` past the end or off a char boundary).
pub fn col16_from(src: &str, starts: &[usize], ls: usize, byte_pos: usize) -> usize {
    let span = &src[ls..byte_pos];
    if span.len() < STRIDE {
        return utf16_len(span);
    }
    let key = (src.as_ptr() as usize, src.len(), starts.as_ptr() as usize, starts.len());
    CACHE.with(|c| {
        let mut cache = c.borrow_mut();
        if cache.key != key {
            cache.key = key;
            cache.lines.clear();
        }
        let points = cache.lines.entry(ls).or_insert_with(|| vec![(ls, 0)]);
        extend(src, points, byte_pos);
        let (at, col) = points[points.partition_point(|&(b, _)| b <= byte_pos) - 1];
        col + utf16_len(&src[at..byte_pos])
    })
}

/// Add checkpoints while the last one is at least `STRIDE` bytes short of
/// `byte_pos`; a last one already past it is left alone.
fn extend(src: &str, points: &mut Vec<(usize, usize)>, byte_pos: usize) {
    let (mut at, mut col) = *points.last().expect("a line's first checkpoint");
    while at + STRIDE <= byte_pos {
        let mut next = at + STRIDE;
        while !src.is_char_boundary(next) {
            next -= 1;
        }
        col += units(&src.as_bytes()[at..next]);
        at = next;
        points.push((at, col));
    }
}

/// UTF-16 units in whole UTF-8 chars: one per lead byte, two for a 4-byte
/// lead (11110xxx, an astral char and so a surrogate pair).
fn units(bytes: &[u8]) -> usize {
    bytes.iter().map(|&b| usize::from(b & 0xC0 != 0x80) + usize::from(b >= 0xF0)).sum()
}
