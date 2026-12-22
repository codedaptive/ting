use ::shared::UnresolvedReference;

use crate::database::base::store_error::StoreError;
use crate::row::RowError;

pub(in crate::database) const PENDING_COUNT_PAGE: usize = 1000;

pub trait SyncReads {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError>;
    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        if files.is_empty() {
            return Ok(0);
        }
        let mut after = 0;
        let mut count = 0;
        loop {
            let page = self.pending_references_in_files_after(files, after, PENDING_COUNT_PAGE, None)?;
            let mut last = after;
            for row in &page {
                last = row.row_id.ok_or(StoreError::Row(RowError::MissingColumn { column: "id" }))?;
            }
            count += page.len();
            if page.len() < PENDING_COUNT_PAGE {
                return Ok(count);
            }
            if last <= after {
                return Err(StoreError::Row(RowError::OutOfRange { column: "id", value: last }));
            }
            after = last;
        }
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError>;
    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError>;
}
