use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;

pub(in crate::database) fn delete_rows_with_ids(
    rows: &dyn RowStore,
    columns: &[(&str, &str)],
    ids: &[&str],
) -> Result<(), StoreError> {
    for &(table, column) in columns {
        for predicate in text_in_chunks(table, column, ids) {
            rows.delete(table, &predicate).map_err(StoreError::Kit)?;
        }
    }
    Ok(())
}
