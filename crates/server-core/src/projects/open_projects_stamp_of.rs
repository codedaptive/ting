use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    pub(super) fn stamp_of(&self, id: &(PathBuf, Option<String>)) -> Option<String> {
        self.stamp.as_ref().map(|stamp| stamp(&id.0, id.1.as_deref()))
    }
}
