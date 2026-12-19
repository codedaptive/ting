use super::bundle_writes::BundleWrites;
use ::store::{BatchReport, Store, StoreBatch, StoreError};

impl BundleWrites for Store {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        Store::write_batch(self, batch)
    }

    fn write_cold_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        Store::write_cold_batch(self, batch)
    }
}
