use super::project_id::ProjectId;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::PathBuf;

impl OpenProjects {
    pub(super) fn stack_of(&self, id: &ProjectId) -> Vec<PathBuf> {
        let Some(stack) = &self.stack else {
            return Vec::new();
        };
        stack(&id.0, id.1.as_deref())
            .iter()
            .map(|file| canonical_with_missing_tail(file))
            .collect()
    }
}
