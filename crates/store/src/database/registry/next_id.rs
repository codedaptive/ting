use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::{Int, Text};

use super::counter_value::counter_value;
use crate::row::RowError;
use crate::StoreError;

pub(super) fn next_id(rows: &dyn RowStore, counter: &str) -> Result<i64, StoreError> {
    let table = "registry_counters";
    let id = counter_value(rows, counter)?;
    let next = id.checked_add(1).ok_or(StoreError::Row(RowError::OutOfRange {
        column: "next_id", value: id,
    }))?;
    rows.upsert(table, BTreeMap::from([
        ("counter".into(), Text(counter.into())),
        ("next_id".into(), Int(next)),
    ]), &["counter".into()]).map_err(StoreError::Kit)?;
    Ok(id)
}
