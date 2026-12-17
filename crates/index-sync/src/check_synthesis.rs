use crate::{open_synthesis, SyncRun};
use graph_data::GraphError;
use graph_api::{MetadataWrites, SyncReads};
use resolve_synthesis::file_opens_synthesis;
use resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;

/// Check the old rows before replacing them. Write the pending flag at most once per sync.
pub fn check_synthesis(
    run: &SyncRun<'_, impl SyncReads + MetadataWrites>,
    pending: &mut bool,
    path: &str,
    content: Option<&str>,
) -> Result<(), GraphError> {
    open_synthesis(
        pending,
        || file_opens_synthesis(run.store, path, content),
        || run.store.set_metadata(SYNTHESIS_PENDING_KEY, "1", run.indexed_at),
    )
}
