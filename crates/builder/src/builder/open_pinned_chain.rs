use std::path::Path;

use super::layer_open_mode::LayerOpenMode;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

pub(super) fn open_pinned_chain(
    state_dir: &Path,
    pins: &[(String, String)],
) -> Result<Box<dyn OverlayBase>, StoreError> {
    LayerOpenMode::Waiting.open_pinned_chain(state_dir, pins, &|| ())
}

impl LayerOpenMode {
    pub(super) fn open_pinned_chain(
        self,
        state_dir: &Path,
        pins: &[(String, String)],
        on_chain_open: &dyn Fn(),
    ) -> Result<Box<dyn OverlayBase>, StoreError> {
        let Some(((identity, branch), above)) = pins.split_first() else {
            return Err(StoreError::NotInRegistry { what: "pins".into() });
        };
        on_chain_open();
        let bottom = match self {
            Self::Waiting => Store::open_graph_reader(state_dir, identity, branch),
            Self::Status => Store::open_status_graph_reader(state_dir, identity, branch),
        };
        let mut chain: Box<dyn OverlayBase> = Box::new(bottom?);
        for (identity, branch) in above {
            let layer = match self {
                Self::Waiting => LayeredStore::open_graph_reader(state_dir, identity, branch, chain),
                Self::Status => LayeredStore::open_status_graph_reader(state_dir, identity, branch, chain),
            };
            chain = Box::new(layer?);
        }
        Ok(chain)
    }
}
