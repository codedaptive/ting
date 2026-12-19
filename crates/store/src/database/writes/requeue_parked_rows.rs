use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;

pub(in crate::database) fn requeue_parked_rows(rows: &dyn RowStore, names: Option<&[&str]>) -> Result<usize, StoreError> {
    let Some(names) = names else {
        return requeue(rows, failed());
    };
    let mut changed = 0;
    for tails in text_in_chunks("unresolved_refs", "name_tail", names) {
        changed += requeue(rows, StoragePredicate::And(vec![failed(), tails]))?;
    }
    Ok(changed)
}

fn failed() -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("unresolved_refs", "status"),
        TypedValue::Text("failed".into()),
    )
}

fn requeue(rows: &dyn RowStore, predicate: StoragePredicate) -> Result<usize, StoreError> {
    let values = BTreeMap::from([("status".to_string(), TypedValue::Text("pending".into()))]);
    rows.update("unresolved_refs", values, &predicate)
        .map_err(StoreError::Kit)
}
