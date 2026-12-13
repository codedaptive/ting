//! `js_parameter_list_matches`: every match of the fork's parameter-list pattern (4fdda779 name-matcher.ts:13777-13796)
//! with the global flag, as `matchAll` gives them.

use crate::list_match_end::list_match_end;
use crate::list_scan::ListScan;

/// The `(start, end)` byte offsets of each match of `jsParameterListPattern(name, 'g')` in `code`: leftmost first,
/// never overlapping (the next search starts at the previous match's end), each ending where the backtracking regex
/// ends it (`list_match_end`). Every match starts at a `(`. Every `(` shares one scan, so a parameter head from
/// which no walk reaches an end is walked once per call; a head that reaches one is walked again by each walk that
/// comes to it.
pub(crate) fn js_parameter_list_matches(code: &str, name: &str) -> Vec<(usize, usize)> {
    let mut matches = Vec::new();
    let mut from = 0;
    let mut scan = ListScan::default();
    for (open, _) in code.match_indices('(') {
        if open < from {
            continue;
        }
        if let Some(end) = list_match_end(code, open, name, &mut scan) {
            matches.push((open, end));
            from = end;
        }
    }
    matches
}
