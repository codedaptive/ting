use crate::open_layer_base::open_layer_base;
use builder_folder::index_folder;
use builder_registry::project_layer_of;
use index_data::ProjectKind;
use index_overlay::{base_claim, overlay_currency_of, OverlayCurrency, OverlayError};
use std::path::Path;
use store_location::database_path_in;
use store_overlay::LayeredStore;
use store_kit::StoreError;

/// `read_layer_currency_in` of `root` in the default index folder.
pub fn read_layer_currency(state_dir: &Path, root: &Path) -> Result<Option<OverlayCurrency>, StoreError> {
    read_layer_currency_in(state_dir, root, None)
}

/// `None` when `root` has no overlay layer record (`project_layer_of`, kind `Overlay`). Otherwise its base is opened
/// read-only in the index folder `folder` (`open_layer_base`; None: the default folder) and its claim checked
/// (`base_claim`), since `overlay_currency_of` reads the layer's own commit and completion, never the base's: a base
/// with no settled revision (`OverlayError::BaseMoving`), or a middle layer whose own base moved
/// (`StoreError::StaleLayer`), is `Stale`. The claim's `job_under_way` is not a
/// refusal here: the reader takes no pin, so a current layer over a base with its incomplete mark set stays `Current`,
/// and its answers carry the incomplete-index label from the stack's completion (server spec rule 56). Then the
/// overlay in that folder of `root` is opened read-only over that base and its `overlay_currency_of` answered; an
/// overlay file not written yet (`StoreError::NoIndex` from the overlay's open) is `Stale`. A base that cannot be
/// opened, and every other store error, is returned. Never writes.
pub fn read_layer_currency_in(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
) -> Result<Option<OverlayCurrency>, StoreError> {
    let Some(layer) = project_layer_of(state_dir, root).filter(|layer| layer.kind == ProjectKind::Overlay) else {
        return Ok(None);
    };
    let base = open_layer_base(state_dir, Path::new(&layer.base), folder)?;
    match base_claim(base.as_ref()) {
        Err(OverlayError::Store(StoreError::StaleLayer { .. })) | Err(OverlayError::BaseMoving) => {
            return Ok(Some(OverlayCurrency::Stale));
        }
        Err(OverlayError::Store(error)) => return Err(error),
        // `NoRevision` and `Vcs` are not answers `base_claim` gives; a claim that is not settled is not current.
        Err(OverlayError::NoRevision | OverlayError::Vcs(_)) => return Ok(Some(OverlayCurrency::Stale)),
        Ok(_) => {}
    }
    match LayeredStore::open_reader(&database_path_in(root, index_folder(folder).as_deref()), base) {
        Ok(reader) => overlay_currency_of(&reader).map(Some),
        Err(StoreError::NoIndex { .. }) => Ok(Some(OverlayCurrency::Stale)),
        Err(error) => Err(error),
    }
}
