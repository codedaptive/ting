use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::{new_index_result, resolve_scoped_step, IndexOptions, ResolutionOutcome};
use ::shared::stop_requested;
use ::store::{Store, StoreError};

pub(super) fn resolve_pending(
    copy: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, StoreError> {
    let mut result = new_index_result(0, 0.0);
    let outcome = resolve_scoped_step(copy, tree, options, &mut result, &mut |_| {}, None, &|| stop_requested(cancel));
    match outcome {
        ResolutionOutcome::Failed { error } => Err(StoreError::Unreadable { path: tree.to_owned(), reason: error }),
        _ => Ok(!result.cancelled && !stop_requested(cancel)),
    }
}
