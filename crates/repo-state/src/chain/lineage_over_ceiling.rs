use std::path::Path;

use super::{read_folder_lineage, FolderLineage};
use crate::Vcs;

pub fn lineage_over_ceiling(vcs: &dyn Vcs, dir: &Path) -> Option<usize> {
    let levels = match read_folder_lineage(vcs, dir).ok()? {
        FolderLineage::Flat | FolderLineage::Unborn => 1,
        FolderLineage::Layers(layers) => layers.len(),
    };
    (!::shared::lineage_within_ceiling(levels)).then_some(levels)
}
