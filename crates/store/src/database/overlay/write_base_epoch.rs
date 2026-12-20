use persistence_kit::RowStore;

use super::overlay_base::OverlayBase;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};

pub(super) fn write_base_epoch(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    updated_at: i64,
) -> Result<(), StoreError> {
    match base.metadata(CONTENT_EPOCH_KEY)? {
        Some(epoch) => upsert_metadata(rows, BASE_CONTENT_EPOCH_KEY, &epoch, updated_at),
        None => delete_metadata(rows, BASE_CONTENT_EPOCH_KEY),
    }
}
