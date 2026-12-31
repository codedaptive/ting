use std::path::Path;

use super::read_folder_lineage;
use super::split_layers::split_layers;
use crate::Vcs;

pub fn lineage_has_layers(vcs: &dyn Vcs, dir: &Path) -> bool {
    read_folder_lineage(vcs, dir).is_ok_and(|lineage| split_layers(&lineage).is_some())
}
