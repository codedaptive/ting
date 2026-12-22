use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::search::counter_clock::counter_clock;
use crate::database::search::read_counter::read_counter;

pub(in crate::database) fn bump_counter(rows: &dyn RowStore, key: &str) -> Result<u64, StoreError> {
    let (start, updated_at) = counter_clock();
    let next = match read_counter(rows, key)? {
        Some(current) => current.saturating_add(1),
        None => start,
    };
    let values = BTreeMap::from([
        ("key".to_string(), TypedValue::Text(key.to_string())),
        ("value".to_string(), TypedValue::Text(next.to_string())),
        ("updated_at".to_string(), TypedValue::Int(updated_at)),
    ]);
    rows.upsert("project_metadata", values, &["key".to_string()])
        .map_err(StoreError::Kit)?;
    Ok(next)
}
