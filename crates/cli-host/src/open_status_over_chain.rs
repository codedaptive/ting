use ::server_core::projects::{open_status_project, StatusProject};
use ::shared::git::canonical_path;
use ::store::location::{index_dir_in, search_index_file_path};
use std::path::Path;

pub(crate) fn open_status_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<StatusProject, String> {
    let Some(opened) = ::builder::open_own_layer(state_dir, root, folder) else {
        return open_status_project(root, &[], folder, Some(&search_index_file_path));
    };
    let root = canonical_path(root);
    let store = opened
        .map_err(|err| format!("Could not open the Ting database at {}: {err}.", index_dir_in(&root, folder).display()))?
        .into_store();
    let db_path = store.path().to_path_buf();
    let search_sidecar = Some(search_index_file_path(&db_path));
    Ok(StatusProject { root, db_path, store, search_sidecar })
}
