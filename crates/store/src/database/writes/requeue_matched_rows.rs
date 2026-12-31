use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicBool;

use persistence_kit::{RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::database::writes::StopOutcome;

pub(in crate::database) fn requeue_matched_rows(
    rows: &dyn RowStore,
    mut matches: Vec<(i64, String)>,
    stop: Option<&AtomicBool>,
    on_match: impl Fn(&StoragePredicate) -> Result<(), StoreError>,
) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
    let mut files = BTreeSet::new();
    let values = BTreeMap::from([("status".to_owned(), TypedValue::Text("pending".into()))]);
    let mut changed = 0;
    let mut stopped = false;
    for chunk in matches.chunks_mut(IN_CHUNK) {
        if shared::stop_requested(stop) {
            stopped = true;
            break;
        }
        let ids: Vec<_> = chunk.iter().map(|(id, _)| *id).collect();
        let predicate = reference_ids_in(&ids);
        on_match(&predicate)?;
        changed += rows
            .update("unresolved_refs", values.clone(), &predicate)
            .map_err(StoreError::Kit)?;
        files.extend(chunk.iter_mut().map(|(_, path)| std::mem::take(path)));
    }
    Ok(StopOutcome { value: (changed, files), stopped })
}
