use std::borrow::Cow;
use std::path::Path;

use super::layer_open_mode::LayerOpenMode;
use ::repo_state::{read_folder_lineage, FolderLineage, Vcs};
use ::store::{LayeredStore, StoreError};

pub fn open_status_own_layer_with(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    vcs: &dyn Vcs,
    lineage: Option<&FolderLineage>,
    on_chain_open: &dyn Fn(),
) -> Option<Result<LayeredStore, StoreError>> {
    let lineage = match lineage {
        Some(read) => Cow::Borrowed(read),
        None => Cow::Owned(read_folder_lineage(vcs, root).ok()?),
    };
    let branches = status_branches(&lineage)?;
    let mode = LayerOpenMode::Status;
    Some(mode.open_registered_layer(state_dir, root, folder, |registry| {
        mode.open_current_generation(state_dir, registry, root, folder, || branches, on_chain_open)
            .map(|opened| opened.map(|(view, _)| view))
    }))
}

pub(super) fn status_branches(lineage: &FolderLineage) -> Option<Vec<String>> {
    let FolderLineage::Layers(levels) = lineage else {
        return None;
    };
    let (_, below) = levels.split_last().filter(|(_, below)| !below.is_empty())?;
    let branches: Option<Vec<String>> = below.iter().map(|level| level.branch.clone()).collect();
    Some(branches.unwrap_or_default())
}
