//! `member_use`: the entry naming the interface member a reached implementation implements (server spec rule 60).
//!
//! It reads the store's symbols, so it has no unit test, and no integration test reaches it yet: it runs only for an
//! indexed conformance, which the `xiu_reachable.rs` rows do not hold.

use tool_orphans_graph::RunState;
use tool_orphans_model::OrphanNode;
use super::named_use::named_use;
use super::ReachUse;
use graph_data::GraphError;

/// The entry naming the node called `s.name` inside `holder`'s lines (the type `indexed_holder` found), the first by
/// line. When `holder` has no such node in its own lines, `holder` itself is named: a pick where the spec is silent,
/// for a Swift protocol requirement, which is not a node, and for a member the index holds outside the type's lines.
pub(super) fn member_use(st: &mut RunState<'_>, s: &OrphanNode, holder: &OrphanNode) -> Result<ReachUse, GraphError> {
    let found = st.store.symbols_overlapping(&holder.path, holder.start_line, holder.end_line)?;
    let member = found.iter()
        .filter(|n| n.name == s.name && n.id != holder.id)
        .filter(|n| n.start_line >= holder.start_line && n.end_line <= holder.end_line)
        .min_by_key(|n| n.start_line);
    Ok(named_use(member.unwrap_or(holder)))
}
