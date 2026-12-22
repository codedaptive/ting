use crate::database::base::store_error::StoreError;
use crate::database::overlay::layer_pending_references::LayerPendingReferences;
use super::shared_reader::SharedReader;

impl LayerPendingReferences for SharedReader {
    fn layer_pending_references(&self) -> Result<Vec<usize>, StoreError> {
        self.pick().layer_pending_references()
    }
}
