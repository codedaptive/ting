use ::search::search::corpus::SearchWriter;
use ::store::location::search_index_file_path;
use ::store::{Store, StoreError};
use ::watch_sync::WatchSyncError;

pub(super) fn fill_graph_search(store: &Store) -> Result<(), WatchSyncError> {
    write_held_rows(store).map_err(|error| {
        let file = search_index_file_path(store.path());
        WatchSyncError::Failed(format!("could not fill the search index {}: {error}", file.display()))
    })
}

fn write_held_rows(store: &Store) -> Result<(), String> {
    let store_error = |error: StoreError| error.to_string();
    let mut writer = SearchWriter::open(store.path())?;
    let mut nodes = Vec::new();
    for path in store.held_paths().map_err(store_error)? {
        nodes.extend(store.nodes_by_file(&path).map_err(store_error)?);
    }
    writer.rebuild(&nodes)?;
    writer.stamp_content_revision(store.content_revision().map_err(store_error)?)
}
