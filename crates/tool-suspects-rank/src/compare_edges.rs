//! `compare_edges`: the order of a target's edges (the fork's `byRank`).

use super::{compare_code_units, SuspectEdge};
use std::cmp::Ordering;

/// Score desc, then caller file, then line (none last), then caller id; text in UTF-16 code-unit order. Each
/// `(score, edge)` is an edge with its score.
pub(crate) fn compare_edges(a: &(u32, SuspectEdge), b: &(u32, SuspectEdge)) -> Ordering {
    let line = |edge: &SuspectEdge| edge.line.map_or(u64::MAX, u64::from);
    b.0.cmp(&a.0)
        .then_with(|| compare_code_units(&a.1.caller_file, &b.1.caller_file))
        .then_with(|| line(&a.1).cmp(&line(&b.1)))
        .then_with(|| compare_code_units(&a.1.caller_id, &b.1.caller_id))
}
