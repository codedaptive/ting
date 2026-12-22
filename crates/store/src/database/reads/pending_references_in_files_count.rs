use persistence_kit::StoragePredicate;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;

impl Store {
    pub fn pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::pending_references_in_files_count(layer, files);
        }
        if files.is_empty() {
            return Ok(0);
        }
        let rows = self.rows();
        let mut count = 0;
        for chunk in text_in_chunks("unresolved_refs", "file_path", &files.iter().map(String::as_str).collect::<Vec<_>>()) {
            let predicate = StoragePredicate::And(vec![text_eq("unresolved_refs", "status", "pending"), chunk]);
            count += rows.count("unresolved_refs", Some(&predicate)).map_err(StoreError::Kit)?;
        }
        Ok(count)
    }
}
