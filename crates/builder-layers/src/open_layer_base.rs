use builder_folder::index_folder;
use builder_registry::project_layer_of;
use index_data::ProjectKind;
use std::path::Path;
use store_location::database_path_in;
use store_overlay::LayeredStore;
use graph_api::OverlayBase;
use store_handle::Store;
use store_kit::StoreError;

/// How many layers deep a base stack is opened before the open is refused. Registration refuses a loop; this bounds
/// the recursion should a loop's records exist anyway.
const MAX_LAYER_DEPTH: usize = 8;

/// The index at `base_root` in the index folder `folder` (None: the default folder) opened for reading:
/// `Store::open_reader` of its database there, or, when `base_root` itself has an overlay layer record
/// (`project_layer_of`, kind `Overlay`), `LayeredStore::open_reader` of its overlay in that folder over its own base,
/// opened the same way. Every layer of the stack is read in the one folder (SPEC rule 39): a base indexed only under
/// another folder name has no index here. A stack deeper than eight layers is `StoreError::Unreadable`. Store errors
/// (no index at a root, a file of the wrong kind) are returned as the open gives them.
pub fn open_layer_base(
    state_dir: &Path,
    base_root: &Path,
    folder: Option<&str>,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    open_at_depth(state_dir, base_root, index_folder(folder).as_deref(), 0)
}

/// `open_layer_base` of `base_root` in the data folder `data_folder`, `depth` layers below the first base asked for.
fn open_at_depth(
    state_dir: &Path,
    base_root: &Path,
    data_folder: Option<&str>,
    depth: usize,
) -> Result<Box<dyn OverlayBase>, StoreError> {
    let path = database_path_in(base_root, data_folder);
    let Some(layer) = project_layer_of(state_dir, base_root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(Box::new(Store::open_reader(&path)?));
    };
    if depth >= MAX_LAYER_DEPTH {
        let reason = format!("its layers stack more than {MAX_LAYER_DEPTH} deep");
        return Err(StoreError::Unreadable { path, reason });
    }
    let below = open_at_depth(state_dir, Path::new(&layer.base), data_folder, depth + 1)?;
    Ok(Box::new(LayeredStore::open_reader(&path, below)?))
}
