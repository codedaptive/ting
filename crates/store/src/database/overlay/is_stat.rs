use ::shared::FileRecord;

use super::overlay_base::OverlayBase;
use super::tombstoned::tombstoned;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(super) fn is_stat(overlay: &Store, base: &dyn OverlayBase, file: &FileRecord) -> Result<bool, StoreError> {
    let same = base.file_by_path(&file.path)?.is_some_and(|held| held.content_hash == file.content_hash);
    if !same || !overlay.nodes_by_file(&file.path)?.is_empty() {
        return Ok(false);
    }
    Ok(!tombstoned(overlay, &file.path)?)
}
