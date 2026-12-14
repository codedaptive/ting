//! `load_ancestors`: the `contains` ancestry of nodes, read a level at a time (fork orphans.ts `loadAncestors`).

use super::run_state::RunState;
use std::collections::HashSet;
use graph_data::GraphError;

/// Reads the `contains` parents of `ids` and of every ancestor above them into the run's parent cache, each node once.
pub fn load_ancestors(st: &mut RunState<'_>, ids: &[String]) -> Result<(), GraphError> {
    let mut seen = HashSet::new();
    let mut frontier: Vec<String> =
        ids.iter().filter(|id| !st.parents.contains_key(*id) && seen.insert(id.as_str())).cloned().collect();
    while !frontier.is_empty() {
        let mut got = st.store.parents(&frontier)?;
        let mut next = Vec::new();
        let mut queued = HashSet::new();
        for id in &frontier {
            let parents = got.remove(id).unwrap_or_default();
            st.parents.insert(id.clone(), parents.clone());
            for parent in parents {
                if !st.parents.contains_key(&parent) && queued.insert(parent.clone()) {
                    next.push(parent);
                }
            }
        }
        frontier = next;
    }
    Ok(())
}
