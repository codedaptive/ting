use super::Engine;
use ::server_core::anchor::own_layer_present_of;
use ::server_core::projects::{folder_key, status_project_over, ProjectHandle};
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

impl Engine {
    pub(crate) fn own_layer_built_for_status(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<bool, ErrorKind>> {
        self.projects.open_status_with(root, folder, || {
            let opened = self.state_dir.as_deref().and_then(|state| {
                ::builder::open_status_own_layer(state, root, folder_key(root, folder).as_deref())
            });
            let built = match &opened {
                Some(Err(error)) if error.is_busy() => Some(Err(ErrorKind::WouldBlock)),
                _ => own_layer_present_of(&opened).map(Ok),
            };
            let handle: Option<Arc<dyn ProjectHandle>> = match opened {
                Some(Ok(store)) => Some(Arc::new(status_project_over(root, store))),
                _ => None,
            };
            (built, handle)
        })
    }
}
