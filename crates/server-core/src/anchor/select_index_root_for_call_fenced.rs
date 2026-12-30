use super::admit::Admit;
use super::fenced_selection::FencedSelection;
use super::select_index_root_probed::select_index_root_probed;
use super::server_data_folder;
use ::shared::git::{canonical_with_missing_tail, default_vcs, git_root_by_stat};
use ::store::location::is_initialized_in;
use std::path::Path;

pub fn select_index_root_for_call_fenced(
    project_path: &Path,
    has_builder: bool,
    fenced: &dyn Fn(&Path) -> bool,
) -> FencedSelection {
    let folder = server_data_folder();
    let git_root = git_root_by_stat(&canonical_with_missing_tail(project_path));
    let inside_git_root =
        |dir: &Path| git_root.as_deref().is_some_and(|root| dir != root && dir.starts_with(root));
    let admits = |dir: &Path| match (fenced(dir), inside_git_root(dir)) {
        (true, true) => Admit::Skip,
        (true, false) => Admit::Stop,
        (false, _) if is_initialized_in(dir, folder.as_deref()) => Admit::Index,
        (false, _) => Admit::Skip,
    };
    match select_index_root_probed(&default_vcs(), project_path, has_builder, &admits) {
        Ok(selected) => FencedSelection::Selected(selected),
        Err(dir) => FencedSelection::Fenced(dir),
    }
}
