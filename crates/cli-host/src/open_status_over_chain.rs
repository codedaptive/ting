use super::own_layer_open_error::own_layer_open_error;
use ::server_core::projects::{
    folder_key, open_status_project, status_project_over, StatusOpenError, StatusProject,
};
use ::store::location::search_index_file_path;
use std::path::Path;

pub fn open_status_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<StatusProject, StatusOpenError> {
    let Some(opened) = ::builder::open_status_own_layer(state_dir, root, folder_key(root, folder).as_deref()) else {
        return open_status_project(root, &[], folder, Some(&search_index_file_path));
    };
    let store = opened.map_err(|err| StatusOpenError::of_store(own_layer_open_error(root, &err), &err))?;
    Ok(status_project_over(root, store))
}
