use std::path::Path;

use repo_state::{read_folder_lineage, FolderLineage, Vcs};

pub fn own_layer_folder(vcs: &dyn Vcs, root: &Path) -> bool {
    matches!(read_folder_lineage(vcs, root), Ok(FolderLineage::Layers(levels)) if levels.len() >= 2)
}
