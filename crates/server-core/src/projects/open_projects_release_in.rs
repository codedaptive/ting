use super::open_projects_folder_key::folder_key;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

impl OpenProjects {
    pub fn release_in(&self, root: &Path, folder: Option<&str>) -> bool {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        self.release_id((root, key))
    }
}
