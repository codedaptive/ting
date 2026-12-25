use super::OpenProjects;
use crate::anchor::select_index_root_with_git;
use ::shared::git::default_vcs;
use std::path::{Path, PathBuf};

impl OpenProjects {
    pub fn select_built_root(
        &self,
        project_path: &Path,
        has_builder: bool,
        folder: Option<&str>,
    ) -> Option<PathBuf> {
        select_index_root_with_git(&default_vcs(), project_path, has_builder, &|dir| {
            self.index_built_in(dir, folder)
        })
    }
}
