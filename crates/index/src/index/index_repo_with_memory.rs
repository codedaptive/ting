use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::{index_repo_seamed, IndexOptions, IndexProgress, IndexResult, IndexSeams};
use ::search::SearchSink;
use ::store::{Store, StoreError};

pub fn index_repo_with_memory(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    memory: u64,
) -> Result<IndexResult, StoreError> {
    index_repo_seamed(
        root,
        store,
        options,
        search,
        progress,
        cancel,
        IndexSeams { memory: Arc::new(move || memory), ..IndexSeams::default() },
    )
}
