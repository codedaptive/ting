//! `Span`: a node's extent by line and column, as the own-span test compares it.

use super::run_state::RunState;
use tool_orphans_model::OrphanNode;
use std::collections::{HashMap, HashSet};

/// A node's extent: lines 1-based, columns as the index records them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// First line.
    pub start_line: u32,
    /// Column of the first line where the node starts.
    pub start_column: u32,
    /// Last line.
    pub end_line: u32,
    /// Column of the last line where the node ends.
    pub end_column: u32,
}

/// The start and end lines of `span`, written `L<start>-L<end>`; `(0, 0)` for any other text.
pub fn span_lines(span: &str) -> (u32, u32) {
    span.strip_prefix('L')
        .and_then(|rest| rest.split_once("-L"))
        .and_then(|(start, end)| Some((number(start)?, number(end)?)))
        .unwrap_or((0, 0))
}

/// A run of ASCII digits as a number (`str::parse` alone would also take a leading `+`).
fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Whether the node `id`, in `path` with `span`, is inside `s`: it is `s`; or it is in `s`'s file and its span lies
/// inside `s`'s by line, then column, at both ends; or `s` is its ancestor over `contains` edges (as far as the run has
/// read the ancestry). Two declarations on one line, neither holding the other, are siblings.
pub fn inside_of(st: &RunState<'_>, s: &OrphanNode, id: &str, path: &str, span: &Span) -> bool {
    let own = Span { start_line: s.start_line, start_column: s.start_column, end_line: s.end_line, end_column: s.end_column };
    id == s.id || (path == s.path && span_inside(span, &own)) || has_ancestor(&st.parents, &s.id, id)
}

/// Whether `inner` lies inside `outer` (a span holds itself), comparing (line, column) at both ends.
fn span_inside(inner: &Span, outer: &Span) -> bool {
    (outer.start_line, outer.start_column) <= (inner.start_line, inner.start_column)
        && (inner.end_line, inner.end_column) <= (outer.end_line, outer.end_column)
}

/// Whether `ancestor` holds `id` over `contains` edges at any depth; a cycle ends at its first repeat.
fn has_ancestor(parents: &HashMap<String, Vec<String>>, ancestor: &str, id: &str) -> bool {
    let mut seen: HashSet<&str> = HashSet::from([id]);
    let mut stack = vec![id];
    while let Some(next) = stack.pop() {
        for parent in parents.get(next).into_iter().flatten() {
            if parent == ancestor {
                return true;
            }
            if seen.insert(parent) {
                stack.push(parent);
            }
        }
    }
    false
}
