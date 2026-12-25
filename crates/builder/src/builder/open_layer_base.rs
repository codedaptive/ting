use std::path::Path;

use super::open_own_layer::open_own_layer;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path_in;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

pub fn open_layer_base(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    open_at_depth(state_dir, base_root, folder, 0)
}

fn open_at_depth(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
    depth: usize,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    let path = database_path_in(base_root, index_folder(folder).as_deref());
    let levels = depth + 1;
    if !::shared::lineage_within_ceiling(levels) {
        return Err(StoreError::Unreadable { path, reason: format!("{levels} lineage levels") });
    }
    if let Some(view) = open_own_layer(state_dir, base_root, folder) {
        return Ok(Box::new(view?));
    }
    let Some(layer) = project_layer_of(state_dir, base_root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(Box::new(Store::open_reader(&path)?));
    };
    let below = open_at_depth(state_dir, Path::new(&layer.base), folder, levels)?;
    Ok(Box::new(LayeredStore::open_reader(&path, below)?))
}
