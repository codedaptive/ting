use ::shared::UnresolvedReference;

use super::read_failed_file_chunks::read_failed_file_chunks;
use crate::database::base::{Store, StoreError};
use crate::database::query::query_mapped::query_mapped;
use crate::row::unresolved_reference_from_row;

impl Store {
    pub(in crate::database) fn failed_references_in_files(
        &self,
        files: &[String],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        read_failed_file_chunks(self.rows().as_ref(), files, |rows, predicate| {
            query_mapped(rows, "unresolved_refs", Some(predicate), &[], None, unresolved_reference_from_row)
        })
    }
}
