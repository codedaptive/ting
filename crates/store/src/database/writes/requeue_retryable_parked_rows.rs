use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::database::writes::retryable_parked_ids::retryable_parked_ids;

pub(in crate::database) fn requeue_retryable_parked_rows(
    rows: &dyn RowStore,
    names: &[&str],
    per_name_ceiling: usize,
    per_module_ceiling: usize,
) -> Result<usize, StoreError> {
    let ids: Vec<i64> =
        retryable_parked_ids(rows, names, per_name_ceiling, per_module_ceiling)?
            .into_iter()
            .collect();
    let values = BTreeMap::from([("status".into(), TypedValue::Text("pending".into()))]);
    let mut changed = 0;
    for chunk in ids.chunks(IN_CHUNK) {
        changed += rows
            .update("unresolved_refs", values.clone(), &reference_ids_in(chunk))
            .map_err(StoreError::Kit)?;
    }
    Ok(changed)
}
