use ::server_core::projects::{database_open_error, ProjectHandle};
use ::store::StoreError;
use ::tool_support::project::{
    open_indexed_project_over, open_indexed_project_over_in, open_indexed_project_over_own_layer,
};
use std::path::Path;
use std::sync::Arc;

pub(crate) fn open_project_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    match ::builder::open_own_layer(state_dir, root, folder) {
        Some(Ok(own)) => open_indexed_project_over_own_layer(root, own),
        Some(Err(err)) => Err(match &err {
            StoreError::NoIndex { path } => database_open_error(path, &err),
            _ => format!("Could not open the Ting database for {}: {err}.", root.display()),
        }),
        None => match folder {
            None => open_indexed_project_over(root, &[]),
            Some(_) => open_indexed_project_over_in(root, &[], folder),
        },
    }
}
