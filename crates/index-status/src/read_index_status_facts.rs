//! `read_index_status_facts`: the index status facts read from a reader.

use std::path::Path;

use ::extract_base::EXTRACTION_VERSION;
use ::store::{IndexRead, StoreError, SyncReads};

use crate::assemble_index_status_facts::assemble_index_status_facts;
use crate::index_status_facts::IndexStatusFacts;
use crate::status_facts_inputs::StatusFactsInputs;
use crate::index_state_key::{FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use index_frameworks::DetectionContext;

/// What the fork's `codegraph status` reports about the index in `reader` (`4fdda779`, `src/index.ts`:1097-1117,
/// 2184-2215, 2992-3013), against this build's `EXTRACTION_VERSION`. The frameworks detected now are those
/// detection finds in `root` over the reader's file paths, and detection runs only when the reader holds the
/// resolver's frameworks at index as a list of names. Nothing is written; a reader error is returned as is. No test
/// of this function pins an error return. A failed query fails `all_files`, and so does a file row that does not
/// decode (as the sync `index_build_facts` test shows).
pub fn read_index_status_facts<R: IndexRead + SyncReads + ?Sized>(
    reader: &R,
    root: &Path,
) -> Result<IndexStatusFacts, StoreError> {
    let index_state = reader.metadata(INDEX_STATE_KEY)?;
    let indexed_with_version = reader.metadata(INDEXED_WITH_VERSION_KEY)?;
    let indexed_with_extraction_version = reader.metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY)?;
    let frameworks_since_index = reader.metadata(FRAMEWORKS_SINCE_INDEX_KEY)?;
    let resolver_frameworks_at_index = reader.metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY)?;
    let files = reader.all_files()?;
    let inputs = StatusFactsInputs {
        index_state: index_state.as_deref(),
        indexed_with_version: indexed_with_version.as_deref(),
        indexed_with_extraction_version: indexed_with_extraction_version.as_deref(),
        frameworks_since_index: frameworks_since_index.as_deref(),
        resolver_frameworks_at_index: resolver_frameworks_at_index.as_deref(),
        last_indexed_at: reader.last_indexed_at()?,
        files: &files,
    };
    Ok(assemble_index_status_facts(&inputs, EXTRACTION_VERSION, || {
        DetectionContext::new(root, &files.iter().map(|file| file.path.clone()).collect::<Vec<_>>()).framework_names()
    }))
}
