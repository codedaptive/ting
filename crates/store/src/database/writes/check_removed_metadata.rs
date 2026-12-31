use crate::database::base::store_error::StoreError;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::revision_key::REVISION_KEY;
use crate::database::search_counts::search_counts_pending_key::SEARCH_COUNTS_PENDING_KEY;
use crate::schema::{
    BASE_CONTENT_EPOCH_KEY, BASE_CONTENT_REVISION_KEY, CONTENT_EPOCH_KEY, COPIED_IN_KEY,
    INDEXED_AT_COMMIT_KEY, INDEX_INCOMPLETE_KEY, LAYER_KIND_KEY,
    WRITE_COUNT_KEY,
};

const RESERVED_KEYS: [&str; 11] = [
    BASE_CONTENT_EPOCH_KEY,
    CONTENT_EPOCH_KEY,
    BASE_CONTENT_REVISION_KEY,
    INDEXED_AT_COMMIT_KEY,
    WRITE_COUNT_KEY,
    INDEX_INCOMPLETE_KEY,
    COPIED_IN_KEY,
    LAYER_KIND_KEY,
    REVISION_KEY,
    CONTENT_REVISION_KEY,
    SEARCH_COUNTS_PENDING_KEY,
];

pub(in crate::database) fn check_removed_metadata(
    metadata: &[(&str, &str)],
    removed: &[&str],
) -> Result<(), StoreError> {
    if let Some(key) = removed.iter().find(|key| RESERVED_KEYS.contains(key)) {
        return Err(StoreError::ReservedMetadataKey { key: key.to_string() });
    }
    match removed.iter().find(|key| metadata.iter().any(|(set, _)| set == *key)) {
        Some(key) => Err(StoreError::MetadataSetAndRemoved { key: key.to_string() }),
        None => Ok(()),
    }
}
