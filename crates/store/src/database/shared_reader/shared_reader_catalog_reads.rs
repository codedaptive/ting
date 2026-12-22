use crate::CatalogReads;
use crate::database::base::store_error::StoreError;
use crate::database::search::CatalogNode;
use super::shared_reader::SharedReader;

impl CatalogReads for SharedReader {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        self.pick().node_catalog_after(after_row_id, limit)
    }
}
