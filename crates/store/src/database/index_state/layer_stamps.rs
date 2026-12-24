use std::sync::PoisonError;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::layer_state::LayerState;
use crate::database::layered::LayerId;
use crate::database::overlay::layer_stamps::LayerStamps;
use crate::database::search::read_revision::read_revision;
use crate::schema::{COPIED_IN_KEY, INDEXED_AT_COMMIT_KEY};

impl LayerStamps for Store {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layer_stamps();
        }
        let state = LayerState {
            layer: LayerId::new(self.path()),
            recorded_revision: self.metadata(INDEXED_AT_COMMIT_KEY)?,
            writes: self.write_count()?,
            completion: self.completion()?,
            origin: self.origin.lock().unwrap_or_else(PoisonError::into_inner).clone(),
        };
        Ok(vec![(
            read_revision(self.rows().as_ref())?.unwrap_or(0),
            state,
            self.metadata(COPIED_IN_KEY)?.is_some(),
        )])
    }
}
