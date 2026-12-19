use std::collections::{BTreeSet, HashMap, HashSet};

use super::held_edges_to_reopen::held_edges_to_reopen;
use ::store::{Store, StoreError};

pub(super) fn reopen_held_edges(
    handle: &Store,
    held: &BTreeSet<String>,
    read_again: &BTreeSet<String>,
    base_changed: &BTreeSet<String>,
) -> Result<usize, StoreError> {
    if base_changed.is_subset(held) {
        return Ok(0);
    }
    let mut sources = Vec::new();
    for path in held.difference(read_again) {
        sources.extend(handle.nodes_by_file(path)?);
    }
    if sources.is_empty() {
        return Ok(0);
    }
    let ids: Vec<&str> = sources.iter().map(|n| n.id.as_str()).collect();
    let edges = handle.edges_out_of(&ids, &[])?;
    let mut seen = HashSet::new();
    let targets: Vec<&str> = edges
        .iter()
        .map(|e| e.target.as_str())
        .filter(|id| seen.insert(*id))
        .collect();
    let target_files: HashMap<String, String> = handle
        .nodes_by_ids(&targets)?
        .into_iter()
        .map(|n| (n.id, n.file_path))
        .collect();
    let (keys, references) = held_edges_to_reopen(&sources, edges, &target_files, held, base_changed);
    if keys.is_empty() {
        return Ok(0);
    }
    handle.replace_edges_by_key_with_references(&keys, &references)
}
