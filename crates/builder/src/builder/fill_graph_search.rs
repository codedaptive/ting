use super::service_shared::ServiceShared;
use ::search::search::corpus::SearchWriter;
use ::store::location::search_index_file_path;
use ::store::{Store, StoreError};

pub(super) fn fill_graph_search(shared: &ServiceShared, store: &Store) {
    if let Err(error) = fill(shared, store) {
        let file = search_index_file_path(store.path());
        shared.log(&format!("could not fill the search index {}: {error}", file.display()));
    }
}

#[cfg(any(test, feature = "test-support"))]
fn fill(shared: &ServiceShared, store: &Store) -> Result<(), String> {
    let hook = shared.graph_search_fill.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match hook {
        Some(hook) => hook(store),
        None => write_held_rows(store),
    }
}

#[cfg(not(any(test, feature = "test-support")))]
fn fill(_: &ServiceShared, store: &Store) -> Result<(), String> {
    write_held_rows(store)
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
