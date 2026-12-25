use std::path::Path;

use ::repo_state::{read_folder_lineage, FolderLineage, Vcs};

pub(super) fn chain_branches(vcs: &dyn Vcs, root: &Path) -> Option<Vec<String>> {
    let Ok(FolderLineage::Layers(levels)) = read_folder_lineage(vcs, root) else {
        return None;
    };
    let (_, below) = levels.split_last().filter(|(_, below)| !below.is_empty())?;
    below.iter().map(|level| level.branch.clone()).collect()
}
