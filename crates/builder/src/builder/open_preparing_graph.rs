use std::path::Path;

use super::open_graph_chain::open_graph_chain;
use ::store::registry::RegistryState;
use ::store::{LayeredStore, Store, StoreError};

pub(super) fn open_preparing_graph(
    state_dir: &Path,
    registry: &RegistryState,
    parent: Option<&str>,
    preparing: &Path,
    create: bool,
) -> Result<Store, StoreError> {
    let Some(parent) = parent else {
        return Store::open_writer(preparing);
    };
    let chain = open_graph_chain(state_dir, registry, parent)?;
    let layer = if create { LayeredStore::create(preparing, chain)? } else { LayeredStore::open(preparing, chain)? };
    Ok(layer.into_store())
}
