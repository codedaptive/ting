use super::Engine;
use ::server_core::anchor::own_layer_built_of;
use ::server_core::projects::{folder_key, status_project_over, ProjectHandle};
use std::path::Path;
use std::sync::Arc;

impl Engine {
    pub(crate) fn own_layer_built_for_status(&self, root: &Path, folder: Option<&str>) -> Option<bool> {
        self.projects.open_status_with(root, folder, || {
            let opened = self.own_layer_open(root, folder_key(root, folder).as_deref());
            let built = own_layer_built_of(&opened);
            let handle: Option<Arc<dyn ProjectHandle>> = match opened {
                Some(Ok(store)) => Some(Arc::new(status_project_over(root, store))),
                _ => None,
            };
            (built, handle)
        })
    }
}
