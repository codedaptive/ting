use super::OpenProjects;
use ::store::location::status_is_initialized_in;
use ::store::StoreError;
use std::path::Path;

impl OpenProjects {
    pub fn status_index_built_in(&self, root: &Path, folder: Option<&str>) -> Result<bool, StoreError> {
        if let Some(check) = &self.status_built_check {
            return check(root, folder);
        }
        match &self.built_check {
            Some(check) => Ok(check(root, folder)),
            None => status_is_initialized_in(root, folder),
        }
    }
}
