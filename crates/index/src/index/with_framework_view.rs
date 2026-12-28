use std::path::Path;

use super::framework_view::FrameworkView;
use ::repo_state::{held_in_folder, with_sparse_view, HeldVerdict};
use ::shared::git::default_vcs;
use ::source_files::DiskFileSource;

pub(crate) fn with_framework_view<R>(
    root: &Path,
    commit_tree: bool,
    read: impl FnOnce(&FrameworkView<'_>) -> R,
) -> R {
    if commit_tree {
        return read(&FrameworkView { files: &DiskFileSource, folder: root, is_left_out: &|_| false, head: None });
    }
    let vcs = default_vcs();
    let held = held_in_folder(&vcs, root);
    with_sparse_view(&vcs, root, |files, folder| {
        read(&FrameworkView {
            files,
            folder,
            is_left_out: &|path| held(path) != HeldVerdict::Held,
            head: files.revision.map(|revision| revision.0.clone()),
        })
    })
}
