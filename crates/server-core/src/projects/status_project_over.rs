use super::StatusProject;
use ::shared::git::canonical_path;
use ::store::location::search_index_file_path;
use ::store::LayeredStore;
use std::path::Path;

pub fn status_project_over(root: &Path, store: LayeredStore) -> StatusProject {
    let store = store.into_store();
    let db_path = store.path().to_path_buf();
    let search_sidecar = Some(search_index_file_path(&db_path));
    StatusProject { root: canonical_path(root), db_path, store, search_sidecar }
}
