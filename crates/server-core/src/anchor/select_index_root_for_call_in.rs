use super::select_index_root_with_git::select_index_root_with_git;
use ::shared::git::default_vcs;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

pub fn select_index_root_for_call_in(
    project_path: &Path,
    has_builder: bool,
    folder: Option<&str>,
) -> Option<PathBuf> {
    select_index_root_with_git(&default_vcs(), project_path, has_builder, &|dir| {
        is_initialized_in(dir, folder)
    })
}
