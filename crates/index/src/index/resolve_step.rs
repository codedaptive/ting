use std::path::Path;

use super::resolve_scoped_step::resolve_scoped_step;
use super::{IndexOptions, IndexProgress, IndexResult, ResolutionOutcome};
use ::store::Store;

pub(super) const DEFAULT_RESOLVE_BATCH: usize = 5_000;

pub(crate) fn resolve_step(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    stop: &dyn Fn() -> bool,
) -> ResolutionOutcome {
    resolve_scoped_step(store, root, options, result, progress, None, stop)
}
