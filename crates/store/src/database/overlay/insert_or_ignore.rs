use std::collections::BTreeMap;

use persistence_kit::{RowStore, StorageError, TypedValue};

use crate::database::base::store_error::StoreError;

pub(in crate::database) fn insert_or_ignore(
    rows: &dyn RowStore,
    table: &str,
    values: BTreeMap<String, TypedValue>,
) -> Result<bool, StoreError> {
    match rows.insert(table, values) {
        Ok(_) => Ok(true),
        Err(StorageError::DuplicateKey { .. }) => Ok(false),
        Err(err) => Err(StoreError::Kit(err)),
    }
}
