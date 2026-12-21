use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use super::reopen_held_edges::reopen_held_edges;
use crate::engine::stopped_result;
use crate::SyncResult;
use ::store::{Store, StoreError};

pub(super) fn reopen_held_edges_with_stop(
    handle: &Store,
    still_held: &BTreeSet<String>,
    read_again: &BTreeSet<String>,
    base_changed: &BTreeSet<String>,
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, StoreError> {
    let mut stopped = false;
    reopen_held_edges(
        still_held,
        read_again,
        base_changed,
        &mut |path| handle.nodes_by_file(path),
        &mut |ids| handle.edges_out_of(ids, &[]),
        &mut |ids| handle.nodes_by_ids(ids),
        &mut |keys, references| {
            handle
                .replace_edges_by_key_with_references_with_stop(keys, references, cancel)
                .map(|outcome| {
                    stopped |= outcome.stopped;
                    outcome.value
                })
        },
    )?;
    if stopped {
        return Ok(stopped_result(cancel));
    }
    Ok(None)
}
