//! Cache full orphan nodes in the order the caller requests them.
use super::RunState;
use tool_orphans_model::OrphanNode;
use graph_data::GraphError;

/// The nodes with `ids`, in order; ids the index does not hold are left out. Ids not yet cached are read in one batch.
pub fn cached_nodes(st: &mut RunState<'_>, ids: &[String]) -> Result<Vec<OrphanNode>, GraphError> {
    let missing: Vec<String> = ids.iter().filter(|id| !st.nodes.contains_key(*id)).cloned().collect();
    if !missing.is_empty() {
        for node in st.store.nodes_by_ids(&missing)? {
            st.nodes.insert(node.id.clone(), node);
        }
    }
    Ok(ids.iter().filter_map(|id| st.nodes.get(id).cloned()).collect())
}
