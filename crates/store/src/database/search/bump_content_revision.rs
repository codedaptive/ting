use persistence_kit::RowStore;

use super::bump_counter::bump_counter;
use super::content_revision_key::CONTENT_REVISION_KEY;
use super::new_content_epoch::new_content_epoch;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::database::query::text_eq::text_eq;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::CONTENT_EPOCH_KEY;

pub(in crate::database) fn bump_content_revision(rows: &dyn RowStore) -> Result<u64, StoreError> {
    let revision = bump_counter(rows, CONTENT_REVISION_KEY)?;
    let predicate = text_eq("project_metadata", "key", CONTENT_EPOCH_KEY);
    if rows
        .query_projected("project_metadata", &["key"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?
        .is_empty()
    {
        upsert_metadata(rows, CONTENT_EPOCH_KEY, &new_content_epoch(revision), now_millis())?;
    }
    Ok(revision)
}
