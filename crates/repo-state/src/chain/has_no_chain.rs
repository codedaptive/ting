use std::path::Path;

use super::read_folder_lineage;
use super::split_layers::split_layers;
use crate::{Vcs, VcsError};

pub fn has_no_chain(vcs: &dyn Vcs, dir: &Path) -> Result<bool, VcsError> {
    Ok(split_layers(&read_folder_lineage(vcs, dir)?).is_none())
}
