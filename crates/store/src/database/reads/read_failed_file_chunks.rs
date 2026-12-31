use persistence_kit::{RowStore, StoragePredicate};

use super::file_path_chunks::file_path_chunks;
use crate::database::base::StoreError;
use crate::database::query::text_eq::text_eq;

pub(in crate::database) fn read_failed_file_chunks<T>(
    rows: &dyn RowStore,
    files: &[String],
    read: impl Fn(&dyn RowStore, &StoragePredicate) -> Result<Vec<T>, StoreError>,
) -> Result<Vec<T>, StoreError> {
    let mut found = Vec::new();
    for paths in file_path_chunks("unresolved_refs", files) {
        let predicate = StoragePredicate::And(vec![paths, text_eq("unresolved_refs", "status", "failed")]);
        found.extend(read(rows, &predicate)?);
    }
    Ok(found)
}
