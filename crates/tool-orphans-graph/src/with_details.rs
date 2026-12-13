//! `with_details`: `BlastNode`s as `OrphanNode`s, their columns and language read in one batch (fork orphans.ts
//! `withDetails`).

use super::run_state::RunState;
use super::span::span_lines;
use tool_orphans_model::OrphanNode;
use store::StoreError;
use tool_support::queries_shared::BlastNode;

/// `raw` as `OrphanNode`s, in order. Nodes not yet cached get their details in one `details` read; a node with no
/// details gets column 0 to the end of its last line and no language.
pub fn with_details(st: &mut RunState<'_>, raw: &[BlastNode]) -> Result<Vec<OrphanNode>, StoreError> {
    let missing: Vec<String> = raw.iter().filter(|n| !st.nodes.contains_key(&n.id)).map(|n| n.id.clone()).collect();
    let details = if missing.is_empty() { Default::default() } else { st.store.details(&missing)? };
    Ok(raw
        .iter()
        .map(|n| {
            st.nodes
                .entry(n.id.clone())
                .or_insert_with(|| {
                    let (start_line, end_line) = span_lines(&n.span);
                    let detail = details.get(&n.id);
                    OrphanNode {
                        id: n.id.clone(),
                        name: n.name.clone(),
                        kind: n.kind.clone(),
                        path: n.path.clone(),
                        start_line,
                        end_line,
                        start_column: detail.map_or(0, |d| d.start_column),
                        end_column: detail.map_or(u32::MAX, |d| d.end_column),
                        language: detail.map(|d| d.language.clone()).unwrap_or_default(),
                    }
                })
                .clone()
        })
        .collect())
}

/// The nodes with `ids`, in order; ids the index does not hold are left out. Ids not yet cached are read in one batch.
pub fn cached_nodes(st: &mut RunState<'_>, ids: &[String]) -> Result<Vec<OrphanNode>, StoreError> {
    let missing: Vec<String> = ids.iter().filter(|id| !st.nodes.contains_key(*id)).cloned().collect();
    if !missing.is_empty() {
        let raw = st.store.nodes_by_ids(&missing)?;
        with_details(st, &raw)?;
    }
    Ok(ids.iter().filter_map(|id| st.nodes.get(id).cloned()).collect())
}
