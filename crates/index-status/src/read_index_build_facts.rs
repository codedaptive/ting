//! `read_index_build_facts`: the index build facts read from a reader.

use ::extract_base::EXTRACTION_VERSION;
use ::store::{IndexRead, StoreError, SyncReads};

use crate::assemble_index_build_facts::assemble_index_build_facts;
use crate::index_build_facts::IndexBuildFacts;
use crate::index_state_key::INDEX_STATE_KEY;
use index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};

/// The build facts of the index in `reader` (`4fdda779`, `src/index.ts`:2184-2215; the fork's MCP `status` reports
/// the stamps and `isIndexStale`, `src/mcp/tools.ts`:9531-9536), against this build's `EXTRACTION_VERSION`: the
/// `index_state`, `indexed_with_version` and `indexed_with_extraction_version` metadata and the reader's last-indexed
/// time. It reads no file records and runs no framework detection, so it answers when a stored file record does not
/// decode. Nothing is written; a reader error is returned as is.
pub fn read_index_build_facts<R: IndexRead + SyncReads + ?Sized>(reader: &R) -> Result<IndexBuildFacts, StoreError> {
    Ok(assemble_index_build_facts(
        reader.metadata(INDEX_STATE_KEY)?.as_deref(),
        reader.metadata(INDEXED_WITH_VERSION_KEY)?.as_deref(),
        reader.metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY)?.as_deref(),
        reader.last_indexed_at()?,
        EXTRACTION_VERSION,
    ))
}
