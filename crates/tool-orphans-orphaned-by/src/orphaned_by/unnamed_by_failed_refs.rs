//! `unnamed_by_failed_refs`: the candidates no failed reference outside the set names (server spec rule 61, its
//! guess condition). Tested through find_orphaned_by_tests.rs.

use tool_orphans_graph::inside_of;
use tool_orphans_graph::load_ancestors;
use tool_orphans_graph::RunState;
use tool_orphans_graph::Span;
use tool_orphans_model::{language_key, FailedRef, OrphanNode};
use super::in_set::in_set;
use graph_data::GraphError;

/// `kept`, in order, less each candidate a failed unresolved reference names (`failed_refs_named`) in its language
/// family (`language_key`), made from outside the set and outside the candidate itself (the own-span test).
pub(super) fn unnamed_by_failed_refs(
    st: &mut RunState<'_>,
    set: &[OrphanNode],
    kept: Vec<OrphanNode>,
) -> Result<Vec<OrphanNode>, GraphError> {
    if kept.is_empty() {
        return Ok(kept);
    }
    let mut names: Vec<String> = Vec::new();
    for c in &kept {
        if !names.contains(&c.name) {
            names.push(c.name.clone());
        }
    }
    let failed = st.store.failed_refs_named(&names)?;
    let from_nodes: Vec<String> = failed.iter().map(|r| r.from_node.clone()).collect();
    load_ancestors(st, &from_nodes)?;
    Ok(kept.into_iter().filter(|c| !failed.iter().any(|r| names_it(st, set, c, r))).collect())
}

fn names_it(st: &RunState<'_>, set: &[OrphanNode], c: &OrphanNode, r: &FailedRef) -> bool {
    let span = Span { start_line: r.from_start, start_column: r.from_start_column, end_line: r.from_end, end_column: r.from_end_column };
    r.name_tail == c.name
        && language_key(&r.language) == language_key(&c.language)
        && !in_set(st, set, &r.from_node, &r.from_path, &span)
        && !inside_of(st, c, &r.from_node, &r.from_path, &span)
}
