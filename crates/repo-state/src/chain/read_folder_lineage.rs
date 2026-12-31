use std::path::Path;

use super::FolderLineage;
use crate::{Lineage, Vcs, VcsError};

pub fn read_folder_lineage(vcs: &dyn Vcs, dir: &Path) -> Result<FolderLineage, VcsError> {
    match vcs.lineage(dir) {
        Err(VcsError::Failed(m)) if m.message == "no commit" => Ok(FolderLineage::Unborn),
        Err(error) => Err(error),
        Ok(Lineage::Flat) => Ok(FolderLineage::Flat),
        Ok(Lineage::Layers(layers)) => Ok(FolderLineage::Layers(layers)),
    }
}
