use std::path::Path;

use super::open_pinned_chain::open_pinned_chain;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

pub(super) fn open_pinned_base(
    state_dir: &Path,
    pins: &[(String, String)],
) -> Result<Box<dyn OverlayBase>, StoreError> {
    match pins {
        [] => Err(StoreError::NotInRegistry { what: "pins".into() }),
        [(identity, branch)] => Ok(Box::new(Store::open_graph_reader(state_dir, identity, branch)?)),
        [below @ .., (identity, branch)] => {
            let below = open_pinned_chain(state_dir, below)?;
            Ok(Box::new(LayeredStore::open_graph_reader(state_dir, identity, branch, below)?))
        }
    }
}
