use crate::database::base::store_error::StoreError;

pub trait LayerPendingReferences {
    fn layer_pending_references(&self) -> Result<Vec<usize>, StoreError>;
}
