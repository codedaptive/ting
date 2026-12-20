use ::builder::registry::project_layer_of;
use ::server_core::projects::{open_status_project, StatusOpener};
use ::server_host::overlay::layer_bases;
use std::path::Path;
use std::sync::Arc;

pub fn status_opener(state_dir: &Path) -> StatusOpener {
    let state = state_dir.to_path_buf();
    Arc::new(move |root, folder| {
        Ok(Arc::new(open_status_project(
            root,
            &layer_bases(root, |at| project_layer_of(&state, at)),
            folder,
            Some(&::search::search::corpus::search_sidecar_path),
        )?))
    })
}
