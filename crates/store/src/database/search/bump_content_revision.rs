use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use persistence_kit::RowStore;

use super::bump_counter::bump_counter;
use super::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::base::store_error::StoreError;
use crate::database::now_millis::now_millis;
use crate::database::query::text_eq::text_eq;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::CONTENT_EPOCH_KEY;

pub(in crate::database) fn bump_content_revision(rows: &dyn RowStore) -> Result<u64, StoreError> {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let revision = bump_counter(rows, CONTENT_REVISION_KEY)?;
    let predicate = text_eq("project_metadata", "key", CONTENT_EPOCH_KEY);
    if rows
        .query_projected("project_metadata", &["key"], Some(&predicate), &[], Some(1), None)
        .map_err(StoreError::Kit)?
        .is_empty()
    {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u32(std::process::id());
        hasher.write_u64(SEQUENCE.fetch_add(1, Ordering::Relaxed));
        hasher.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos());
        let epoch = format!("{revision}-{:016x}", hasher.finish());
        upsert_metadata(rows, CONTENT_EPOCH_KEY, &epoch, now_millis())?;
    }
    Ok(revision)
}
