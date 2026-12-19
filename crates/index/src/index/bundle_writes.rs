use ::store::{BatchReport, StoreBatch, StoreError};

pub(crate) trait BundleWrites {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError>;
    fn write_cold_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError>;
}
