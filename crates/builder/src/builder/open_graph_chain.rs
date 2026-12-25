use std::path::Path;
use std::sync::Arc;

use ::store::registry::RegistryState;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

pub(super) fn open_graph_chain(
    state_dir: &Path,
    registry: &RegistryState,
    identity: &str,
) -> Result<Arc<dyn OverlayBase>, StoreError> {
    let graph = registry
        .graphs
        .iter()
        .find(|graph| graph.identity.as_deref() == Some(identity))
        .ok_or_else(|| StoreError::NotInRegistry { what: format!("graph {identity}") })?;
    let chain: Arc<dyn OverlayBase> = match &graph.parent {
        None => Arc::new(Store::open_graph_reader(state_dir, identity)?),
        Some(parent) => Arc::new(LayeredStore::open_graph_reader(
            state_dir,
            identity,
            open_graph_chain(state_dir, registry, parent)?,
        )?),
    };
    Ok(chain)
}
