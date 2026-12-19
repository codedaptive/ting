use std::collections::{BTreeSet, HashSet};

use crate::engine::{
    definition_delta, definition_pairs, resurrect_stale_resolution_edges, RETRY_PER_MODULE_CEILING,
    RETRY_PER_NAME_CEILING,
};
use ::store::{Store, StoreError};

pub(super) fn return_to_base(
    handle: &Store,
    paths: &[String],
    stamp: i64,
) -> Result<(), StoreError> {
    let before = definition_pairs(handle, paths)?;
    let names: BTreeSet<_> = before.iter().map(|(_, name)| name.clone()).collect();
    let own: HashSet<_> = paths.iter().cloned().collect();
    resurrect_stale_resolution_edges(handle, &Vec::from_iter(names), &own, None)?;
    handle.return_paths_to_base(&paths.iter().map(String::as_str).collect::<Vec<_>>())?;
    let delta = definition_delta(&before, &definition_pairs(handle, paths)?);
    if crate::engine::delta_opens_synthesis(handle, paths, &delta)? {
        handle.set_metadata(::resolve::synthesis::SYNTHESIS_PENDING_KEY, "1", stamp)?;
    }
    if !delta.is_empty() {
        handle.requeue_retryable_parked_references(
            &delta.iter().map(String::as_str).collect::<Vec<_>>(),
            RETRY_PER_NAME_CEILING,
            RETRY_PER_MODULE_CEILING,
        )?;
    }
    Ok(())
}
