use std::path::Path;

use super::framework_view::FrameworkView;
use ::repo_state::{held_in_folder, with_sparse_view, HeldVerdict};
use ::shared::git::default_vcs;

pub(crate) fn with_framework_view<R>(root: &Path, read: impl FnOnce(&FrameworkView<'_>) -> R) -> R {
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
