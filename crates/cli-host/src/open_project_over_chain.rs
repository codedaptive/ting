use super::own_layer_open_error::own_layer_open_error;
use ::server_core::projects::ProjectHandle;
use ::tool_support::project::{
    open_indexed_project_over, open_indexed_project_over_in, open_indexed_project_over_own_layer,
};
use std::path::Path;
use std::sync::Arc;

pub fn open_project_over_chain(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Arc<dyn ProjectHandle>, String> {
    match ::builder::open_own_view_with_root_graph(state_dir, root, folder) {
        Some(Ok(own)) => {
            open_indexed_project_over_own_layer(root, own.view, own.root_graph, &own.root_graph_file)
        }
        Some(Err(err)) => Err(own_layer_open_error(root, &err)),
        None => match folder {
            None => open_indexed_project_over(root, &[]),
            Some(_) => open_indexed_project_over_in(root, &[], folder),
        },
    }
}
