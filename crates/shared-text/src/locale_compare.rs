//! `locale_compare`: the fork's `localeCompare`, the order its answers sort names and paths in. Shared because tools
//! (file lists, type hierarchy, explore headers) and sync (the build's top unsupported extensions) sort with it.
//! Its reach is printable ASCII; other characters sort differently from the fork.

use std::cmp::Ordering;

/// ASCII space, punctuation and symbols in ICU root collation order (read from Node's `localeCompare`).
const ICU_PUNCTUATION: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

/// The fork's `localeCompare` (ICU root collation) on printable ASCII: compared first ignoring case, with space,
/// punctuation and symbols (in ICU's order) before digits and digits before letters; on a tie, lowercase before
/// uppercase at the first difference, then byte order. Control and non-ASCII characters compare by code point
/// after letters, which can differ from ICU.
pub fn locale_compare(a: &str, b: &str) -> Ordering {
    let primary = |c: char| -> (u8, u32) {
        match c {
            '0'..='9' => (1, c as u32),
            'a'..='z' | 'A'..='Z' => (2, c.to_ascii_lowercase() as u32),
            c => match ICU_PUNCTUATION.find(c) {
                Some(rank) => (0, rank as u32),
                None => (3, c as u32),
            },
        }
    };
    let by_primary = a.chars().map(primary).cmp(b.chars().map(primary));
    let tertiary = || {
        let case = |c: char| u8::from(c.is_ascii_uppercase());
        a.chars().map(case).cmp(b.chars().map(case))
    };
    by_primary.then_with(tertiary).then_with(|| a.cmp(b))
}
