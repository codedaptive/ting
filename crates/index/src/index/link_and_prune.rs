use std::path::Path;

use super::link_after_write::link_after_write;
use super::{IndexOptions, IndexProgress, IndexResult};
use ::store::Store;

pub(super) fn link_and_prune(
    store: &Store,
    root: &Path,
    options: &IndexOptions,
    fresh: bool,
    indexed_at: i64,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
) {
    let _ = link_after_write(store, root, options, fresh, indexed_at, result, progress, &mut |_, _| Ok(()));
}
