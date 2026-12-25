use std::path::Path;

use ::store::{LayeredStore, OverlayBase, Store, StoreError};

pub(super) fn open_pinned_chain(
    state_dir: &Path,
    pins: &[(String, String)],
) -> Result<Box<dyn OverlayBase>, StoreError> {
    let Some(((identity, branch), above)) = pins.split_first() else {
        return Err(StoreError::NotInRegistry { what: "pins".into() });
    };
    let mut chain: Box<dyn OverlayBase> = Box::new(Store::open_graph_reader(state_dir, identity, branch)?);
    for (identity, branch) in above {
        chain = Box::new(LayeredStore::open_graph_reader(state_dir, identity, branch, chain)?);
    }
    Ok(chain)
}
