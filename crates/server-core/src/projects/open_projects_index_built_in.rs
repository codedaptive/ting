use super::OpenProjects;
use ::store::location::is_initialized_in;
use std::path::Path;

impl OpenProjects {
    pub fn index_built_in(&self, root: &Path, folder: Option<&str>) -> bool {
        match &self.built_check {
            Some(check) => check(root, folder),
            None => is_initialized_in(root, folder),
        }
    }
}
