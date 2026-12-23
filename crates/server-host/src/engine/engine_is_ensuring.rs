use super::Engine;
use std::path::Path;

impl Engine {
    pub(crate) fn is_ensuring(&self, root: &Path, folder: Option<&str>) -> bool {
        self.ensures_started.lock().unwrap_or_else(|e| e.into_inner())
            .contains(&(root.to_path_buf(), folder.map(str::to_owned)))
    }
}
