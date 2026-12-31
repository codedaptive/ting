use crate::database::base::store_error::StoreError;
use crate::database::index_state::LayerState;
use crate::database::overlay::layer_stamps::LayerStamps;
use super::shared_reader::SharedReader;

impl LayerStamps for SharedReader {
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError> {
        self.pick().layer_stamps()
    }
}
