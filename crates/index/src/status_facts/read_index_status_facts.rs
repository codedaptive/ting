use std::path::Path;

use ::extract_base::EXTRACTION_VERSION;
use ::shared::git::default_vcs;
use ::store::{FileReads, IndexLayer, StoreError, SyncReads};

use super::{
    assemble_index_status_facts, frameworks_detected_now, IndexStatusFacts, StatusFactsInputs,
    FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY,
};
use crate::git_state::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use crate::index::with_framework_view;

pub fn read_index_status_facts<R: FileReads + IndexLayer + SyncReads + ?Sized>(
    reader: &R,
    root: &Path,
) -> Result<IndexStatusFacts, StoreError> {
    let index_state = reader.metadata(INDEX_STATE_KEY)?;
    let indexed_with_version = reader.metadata(INDEXED_WITH_VERSION_KEY)?;
    let indexed_with_extraction_version = reader.metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY)?;
    let frameworks_since_index = reader.metadata(FRAMEWORKS_SINCE_INDEX_KEY)?;
    let resolver_frameworks_at_index = reader.metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY)?;
    let inputs = StatusFactsInputs {
        index_state: index_state.as_deref(),
        indexed_with_version: indexed_with_version.as_deref(),
        indexed_with_extraction_version: indexed_with_extraction_version.as_deref(),
        frameworks_since_index: frameworks_since_index.as_deref(),
        resolver_frameworks_at_index: resolver_frameworks_at_index.as_deref(),
        last_indexed_at: reader.last_indexed_at()?,
        health: reader.index_health()?,
    };
    let mut path_error = None;
    let facts = assemble_index_status_facts(inputs, EXTRACTION_VERSION, || match reader.file_paths() {
        Ok(paths) => with_framework_view(&default_vcs(), root, false, &paths, |view| {
            frameworks_detected_now(view, &paths)
        })
        .ok()
        .flatten(),
        Err(error) => {
            path_error = Some(error);
            Some(Vec::new())
        }
    });
    match path_error {
        Some(error) => Err(error),
        None => Ok(facts),
    }
}
