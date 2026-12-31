use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::index_repo_with::index_repo_with;
use super::index_seams::IndexSeams;
use super::{now_ms, IndexOptions, IndexProgress, IndexResult};
use crate::engine::scope_digest;
use ::search::SearchSink;
use ::shared::git::default_vcs;
use ::store::Store;
use ::store::StoreError;

pub(crate) fn index_repo_seamed(
    root: &Path,
    store: &Store,
    options: &IndexOptions,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
    seams: IndexSeams,
) -> Result<IndexResult, StoreError> {
    let indexed_at = options.indexed_at.unwrap_or_else(now_ms);
    let scope_digest = options.scope_digest.clone().or_else(|| options.git.map(|vcs| scope_digest(vcs, root)));
    let options = IndexOptions { indexed_at: Some(indexed_at), scope_digest, ..options.clone() };
    index_repo_with(root, store, &options, search, progress, cancel, seams, &default_vcs())
}
