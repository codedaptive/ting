//! `set_aside_lines`: the blank separator lines seeding does not count in one changed range.

use ::search::search::is_js_whitespace;
use std::collections::BTreeSet;
use tool_support::queries_shared::{Hunk, LineRange};

/// The lines of `range` that seeding sets aside (blast.ts:221-233): the blank lines added by a hunk that removes
/// nothing, the separators git includes beside a new function or method. `hunk` is the range's hunk when its
/// start and end equal the range's, else `None`, and then nothing is set aside.
///
/// A hunk `apply_hunks` read (`shape` set) is judged on every line of its body, so the text caps change nothing.
/// A hunk built by hand (no shape) is judged on the text it carries: its blank `+` lines are set aside when it
/// carries no `-` line. A range of nothing but set-aside lines counts them all, so the result is then empty.
pub(crate) fn set_aside_lines(hunk: Option<&Hunk>, range: &LineRange) -> BTreeSet<u32> {
    let within = |n: u32| n >= range.start && n <= range.end;
    let mut aside = BTreeSet::new();
    match hunk.map(|h| (h, &h.shape)) {
        Some((_, Some(shape))) if shape.removed == 0 => {
            aside.extend(shape.blank_added.iter().copied().filter(|&n| within(n)));
        }
        Some((h, None)) if !h.lines.iter().any(|l| l.sign == '-') => {
            aside.extend(
                h.lines
                    .iter()
                    .filter(|l| l.sign == '+' && l.text.chars().all(is_js_whitespace))
                    .filter_map(|l| l.n)
                    .filter(|&n| within(n)),
            );
        }
        _ => {}
    }
    // A range of nothing but set-aside lines counts them all.
    if aside.len() as u64 == u64::from(range.end - range.start) + 1 {
        aside.clear();
    }
    aside
}
