//! `file_opens_synthesis`: whether changing one file makes synthesis due (fork 4fdda779, src/index.ts:1240-1242,
//! 1723-1724).

use crate::has_synthesis_pattern::has_synthesis_pattern;
use graph_data::GraphError;
use graph_api::SyncReads;

/// True when a synthesized edge touches `path`, synthesis read `path` on its last run, or the new `content` passes
/// `has_synthesis_pattern`, checked in that order and stopping at the first true. Call it before the file's rows
/// are replaced or deleted: the store deletes the file's synthesis-input row with them.
pub fn file_opens_synthesis(
    store: &dyn SyncReads,
    path: &str,
    content: Option<&str>,
) -> Result<bool, GraphError> {
    Ok(store.has_synthesized_edges_touching_file(path)?
        || store.was_synthesis_input(path)?
        || content.is_some_and(|c| has_synthesis_pattern(path, c)))
}
