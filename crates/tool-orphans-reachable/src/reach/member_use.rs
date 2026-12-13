//! `member_use`: the entry naming the interface member a reached implementation implements (server spec rule 60).
//!
//! It reads the store's symbols, so it has no unit test, and no integration test reaches it yet: it runs only for an
//! indexed conformance, which the `xiu_reachable.rs` rows do not hold.

use tool_orphans_graph::span_lines;
use tool_orphans_graph::with_details;
use tool_orphans_graph::RunState;
use tool_orphans_model::OrphanNode;
use super::named_use::named_use;
use super::ReachUse;
use store::StoreError;

/// The entry naming the node called `s.name` inside `holder`'s lines (the type `indexed_holder` found), the first by
/// line. When `holder` has no such node in its own lines, `holder` itself is named: a pick where the spec is silent,
/// for a Swift protocol requirement, which is not a node, and for a member the index holds outside the type's lines.
pub(super) fn member_use(st: &mut RunState<'_>, s: &OrphanNode, holder: &OrphanNode) -> Result<ReachUse, StoreError> {
    let inside = |span: &str| {
        let (start, end) = span_lines(span);
        start >= holder.start_line && end <= holder.end_line
    };
    let mut found: Vec<_> = st
        .store
        .symbols_overlapping(&holder.path, holder.start_line, holder.end_line)?
        .into_iter()
        .filter(|n| n.name == s.name && n.id != holder.id && inside(&n.span))
        .collect();
    found.sort_by_key(|n| span_lines(&n.span).0);
    found.truncate(1);
    Ok(match with_details(st, &found)?.first() {
        Some(member) => named_use(member),
        None => named_use(holder),
    })
}
