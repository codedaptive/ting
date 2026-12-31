use ::shared::FileRecord;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::file_record_from_row;

impl Store {
    pub fn files_by_paths(&self, paths: &[&str]) -> Result<Vec<FileRecord>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::files_by_paths(layer, paths);
        }
        let rows = self.rows();
        let mut files = Vec::new();
        for predicate in text_in_chunks("files", "path", paths) {
            files.extend(query_mapped(
                rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row,
            )?);
        }
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }
}
