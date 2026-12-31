use std::path::Path;

use super::framework_view::FrameworkView;
use super::left_out_batch::LeftOutBatch;
use ::repo_state::{held_in_folder, with_sparse_view, HeldVerdict, SparseNotRead};
use ::shared::git::Vcs;
use ::shared::FileSource;
use ::source_files::DiskFileSource;

const LEFT_OUT_BATCH_FILES: usize = 256;

pub(crate) fn with_framework_view<V: Vcs + Sync, R>(
    vcs: &V,
    root: &Path,
    commit_tree: bool,
    paths: &[String],
    read: impl FnOnce(&FrameworkView<'_>) -> R,
) -> Result<R, SparseNotRead> {
    if commit_tree {
        return Ok(read(&FrameworkView { files: &DiskFileSource, folder: root, is_left_out: &|_| false, head: None }));
    }
    let held = held_in_folder(vcs, root);
    if paths.iter().any(|path| held(path) == HeldVerdict::Unknown) {
        return Err(SparseNotRead);
    }
    let is_left_out = |path: &str| held(path) == HeldVerdict::NotHeld;
    with_sparse_view(vcs, root, |files, folder| {
        let left_out = paths
            .iter()
            .filter(|path| is_left_out(path))
            .map(|path| files.canonicalize(&folder.join(path)).unwrap_or_else(|_| folder.join(path)))
            .collect();
        read(&FrameworkView {
            files: &LeftOutBatch::new(files, left_out, LEFT_OUT_BATCH_FILES),
            folder,
            is_left_out: &is_left_out,
            head: files.revision.map(|revision| revision.0.clone()),
        })
    })
}
