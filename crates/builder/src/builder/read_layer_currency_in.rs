use std::path::Path;

use super::open_layer_base_held::open_layer_base_held;
use crate::folder::{index_folder, LiveHandle};
use crate::registry::{project_layer_of, ProjectKind};
use ::index::overlay::{base_claim, overlay_currency_of, OverlayCurrency, OverlayError};
use ::store::location::database_path_in;
use ::store::{LayeredStore, StoreError};

pub fn read_layer_currency_in(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Option<OverlayCurrency>, StoreError> {
    let Some(layer) = project_layer_of(state_dir, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(None);
    };
    let base = open_layer_base_held(state_dir, Path::new(&layer.base), folder)?;
    match base_claim(base.store.as_ref()) {
        Err(OverlayError::Store(StoreError::StaleLayer { .. })) | Err(OverlayError::BaseMoving) => {
            return Ok(Some(OverlayCurrency::Stale));
        }
        Err(OverlayError::Store(error)) => return Err(error),
        Err(OverlayError::NoRevision | OverlayError::Vcs(_)) => return Ok(Some(OverlayCurrency::Stale)),
        Ok(_) => {}
    }
    let db = database_path_in(root, index_folder(folder).as_deref());
    let _live = LiveHandle::open(&db, "a layer currency read");
    let reader = LayeredStore::open_reader(&db, base.store);
    match reader {
        Ok(reader) => overlay_currency_of(&reader).map(Some),
        Err(StoreError::NoIndex { .. }) => Ok(Some(OverlayCurrency::Stale)),
        Err(error) => Err(error),
    }
}
