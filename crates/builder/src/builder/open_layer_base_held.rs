use std::path::Path;

use super::with_base_handles::WithBaseHandles;
use crate::folder::{index_folder, LiveHandle};
use crate::registry::{project_layer_of, ProjectKind};
use ::store::location::database_path_in;
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

const MAX_LAYER_DEPTH: usize = 8;

pub(super) fn open_layer_base_held(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
) -> Result<WithBaseHandles<Box<dyn OverlayBase>>, StoreError> {
    let mut handles = Vec::new();
    let store = open_at_depth(state_dir, base_root, index_folder(folder).as_deref(), &mut handles)?;
    Ok(WithBaseHandles { store, handles: handles.into() })
}

fn open_at_depth(
    state_dir: &Path,
    base_root: &Path,
    data_folder: Option<&str>,
    handles: &mut Vec<LiveHandle>,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    let path = database_path_in(base_root, data_folder);
    handles.push(LiveHandle::open(&path, "a layer base read"));
    let Some(layer) = project_layer_of(state_dir, base_root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(Box::new(Store::open_reader(&path)?));
    };
    if handles.len() > MAX_LAYER_DEPTH {
        let reason = format!("its layers stack more than {MAX_LAYER_DEPTH} deep");
        return Err(StoreError::Unreadable { path, reason });
    }
    let below = open_at_depth(state_dir, Path::new(&layer.base), data_folder, handles)?;
    Ok(Box::new(LayeredStore::open_reader(&path, below)?))
}
