use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::insert_or_ignore::insert_or_ignore;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn tombstone_path(rows: &dyn RowStore, path: &str) -> Result<bool, StoreError> {
    let values = BTreeMap::from([("path".to_string(), TypedValue::Text(path.to_string()))]);
    insert_or_ignore(rows, "path_tombstones", values)
}
