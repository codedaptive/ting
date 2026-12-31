use std::collections::BTreeMap;

use persistence_kit::RowStore;
use persistence_kit::TypedValue::Int;

use crate::StoreError;

pub(super) fn record_rebuild(rows: &dyn RowStore, now: i64) -> Result<(), StoreError> {
    rows.insert("registry_rebuilds", BTreeMap::from([("rebuilt_at".into(), Int(now))]))
        .map_err(StoreError::Kit)?;
    Ok(())
}
