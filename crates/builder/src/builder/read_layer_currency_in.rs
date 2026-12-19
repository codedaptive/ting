use std::path::Path;

use super::open_layer_base::open_layer_base;
use crate::folder::index_folder;
use crate::registry::{project_layer_of, ProjectKind};
use ::index::overlay::{base_claim, layer_currency_over, OverlayCurrency, OverlayError};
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
    let base = open_layer_base(state_dir, Path::new(&layer.base), folder)?;
    let claim = match base_claim(base.as_ref()) {
        Err(OverlayError::Store(StoreError::StaleLayer { .. })) | Err(OverlayError::BaseMoving) => {
            return Ok(Some(OverlayCurrency::Stale));
        }
        Err(OverlayError::Store(error)) => return Err(error),
        Err(OverlayError::NoRevision | OverlayError::Vcs(_)) => return Ok(Some(OverlayCurrency::Stale)),
        Ok(claim) => claim,
    };
    match LayeredStore::open_reader(&database_path_in(root, index_folder(folder).as_deref()), base) {
        Ok(reader) => layer_currency_over(&reader, &claim).map(Some),
        Err(StoreError::NoIndex { .. }) => Ok(Some(OverlayCurrency::Stale)),
        Err(error) => Err(error),
    }
}
