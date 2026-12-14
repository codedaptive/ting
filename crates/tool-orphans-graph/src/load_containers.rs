//! `load_containers`: the `contains` parents and containing types of the added symbols (fork orphans.ts
//! `findOrphans`, "containing types").

use super::cached_nodes::cached_nodes;
use super::run_state::RunState;
use super::type_kinds::TYPE_KINDS;
use tool_orphans_model::OrphanNode;
use std::collections::HashSet;
use graph_data::GraphError;

/// Reads the parents of every added symbol in one batch, into the run's parent cache, and keeps the type nodes among
/// them as each symbol's containing types.
pub(super) fn load_containers(st: &mut RunState<'_>, added: &[OrphanNode]) -> Result<(), GraphError> {
    let ids: Vec<String> = added.iter().map(|s| s.id.clone()).collect();
    let mut parents = st.store.parents(&ids)?;
    let mut all = Vec::new();
    let mut seen = HashSet::new();
    for id in &ids {
        let of_id = parents.remove(id).unwrap_or_default();
        all.extend(of_id.iter().filter(|p| seen.insert(p.to_string())).cloned());
        st.parents.entry(id.clone()).or_insert(of_id);
    }
    cached_nodes(st, &all)?;
    for s in added {
        let of_s = st.parents.get(&s.id).cloned().unwrap_or_default();
        let types = cached_nodes(st, &of_s)?.into_iter().filter(|p| TYPE_KINDS.contains(&p.kind.as_str())).collect();
        st.containing.insert(s.id.clone(), types);
    }
    Ok(())
}
