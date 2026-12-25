use ::server_core::projects::{open_status_project, StatusProject};
use ::shared::git::canonical_path;
use ::store::location::search_index_file_path;
use ::store::StoreError;
use std::path::Path;

pub(crate) fn open_status_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<StatusProject, String> {
    let Some(opened) = ::builder::open_own_layer(state_dir, root, folder) else {
        return open_status_project(root, &[], folder, Some(&search_index_file_path));
    };
    let store = opened.map_err(|err| match &err {
        StoreError::NoIndex { path } => format!("Could not open the Ting database at {}: {err}.", path.display()),
        _ => format!("Could not open the Ting database for {}: {err}.", root.display()),
    })?;
    let store = store.into_store();
    let db_path = store.path().to_path_buf();
    let search_sidecar = Some(search_index_file_path(&db_path));
    Ok(StatusProject { root: canonical_path(root), db_path, store, search_sidecar })
}
