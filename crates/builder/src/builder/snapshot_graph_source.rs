use std::path::Path;

use super::open_graph_chain::open_graph_chain;
use ::store::registry::{GraphRecord, RegistryState};
use ::store::{LayeredStore, Store, StoreError};

pub(super) fn snapshot_graph_source(
    state_dir: &Path,
    registry: &RegistryState,
    source: &GraphRecord,
    preparing: &Path,
) -> Result<(), StoreError> {
    let identity = source.identity.as_deref().ok_or_else(|| StoreError::NotInRegistry {
        what: format!("identity of graph {}", source.graph_id),
    })?;
    let branch = source.branches.first().ok_or_else(|| StoreError::NotInRegistry {
        what: format!("branch of graph {identity}"),
    })?;
    match &source.parent {
        None => Store::open_graph_reader(state_dir, identity, branch)?.snapshot_graph(preparing),
        Some(parent) => {
            let chain = open_graph_chain(state_dir, registry, parent)?;
            LayeredStore::open_graph_reader(state_dir, identity, branch, chain)?.snapshot_graph(preparing)
        }
    }
}
