use crate::delete_rows_of_file;
use graph_data::EdgeKey;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use store_connection::Database;
use store_connection::SEARCH_COUNTS_PENDING_KEY;
use store_kit::StoreError;
use store_query::text_eq;
use store_query::IN_CHUNK;
use store_revisions::CONTENT_REVISION_KEY;
use store_revisions::REVISION_KEY;
use store_row::ABSENT_COORDINATE;
use store_schema::BASE_CONTENT_REVISION_KEY;
use graph_data::status::COPIED_IN_KEY;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use graph_data::status::INDEX_INCOMPLETE_KEY;
use store_schema::LAYER_KIND_KEY;
use graph_data::status::WRITE_COUNT_KEY;

/// The metadata keys the store reads or maintains as state; a removal list never deletes them.
const RESERVED_KEYS: [&str; 9] = [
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

/// `Ok` when no key of `removed` is reserved and none is also a key of `metadata`. Otherwise the first reserved key
/// of `removed` is `StoreError::ReservedMetadataKey`; with none reserved, the first key of `removed` that `metadata`
/// also sets is `StoreError::MetadataSetAndRemoved`.
pub fn check_removed_metadata(metadata: &[(&str, &str)], removed: &[&str]) -> Result<(), StoreError> {
    if let Some(key) = removed.iter().find(|key| RESERVED_KEYS.contains(key)) {
        return Err(StoreError::ReservedMetadataKey { key: key.to_string() });
    }
    match removed.iter().find(|key| metadata.iter().any(|(set, _)| set == *key)) {
        Some(key) => Err(StoreError::MetadataSetAndRemoved { key: key.to_string() }),
        None => Ok(()),
    }
}

/// Delete the `edges` rows whose `id` is in `edge_ids` on `rows` (the caller's transaction), one `DELETE ... WHERE
/// id IN (...)` per `IN_CHUNK` ids in the order given (the fork's `deleteEdgesByIds`). Returns the rows removed: an
/// unknown id removes nothing and a repeated one counts once.
pub fn delete_edge_rows(rows: &dyn RowStore, edge_ids: &[i64]) -> Result<usize, StoreError> {
    let mut removed = 0;
    for chunk in edge_ids.chunks(IN_CHUNK) {
        let values = chunk.iter().map(|id| TypedValue::Int(*id)).collect();
        let predicate = StoragePredicate::In(Column::new("edges", "id"), values);
        removed += rows.delete("edges", &predicate).map_err(StoreError::Kit)?;
    }
    Ok(removed)
}

/// Delete the `edges` row each of `keys` names on `rows` (the caller's transaction), one `DELETE` per key in the
/// order given; the key-named twin of `delete_edge_rows`. Returns the rows removed: an unknown key removes nothing
/// and a repeated one counts once, since its second delete finds no row.
pub fn delete_edge_rows_by_key(rows: &dyn RowStore, keys: &[EdgeKey]) -> Result<usize, StoreError> {
    let mut removed = 0;
    for key in keys {
        removed += rows.delete("edges", &key_matches(key)).map_err(StoreError::Kit)?;
    }
    Ok(removed)
}

/// The `edges` row with `key`'s columns, with an absent coordinate as `edge_to_columns` stores it.
fn key_matches(key: &EdgeKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq("edges", "source", &key.source),
        text_eq("edges", "target", &key.target),
        text_eq("edges", "kind", key.kind.as_str()),
        coordinate_eq("line", key.line),
        coordinate_eq("col", key.col),
    ])
}

/// `edges.column = value`, or `ABSENT_COORDINATE` for `None`.
fn coordinate_eq(column: &str, value: Option<u32>) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("edges", column), TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from)))
}

/// `delete_edges_by_id`: remove edges by their row id.
pub fn delete_edges_by_id(db: &Database, edge_ids: &[i64]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| delete_edge_rows(rows, edge_ids))
}

/// `delete_edges_by_key`: remove edges named by their unique key.
pub fn delete_edges_by_key(db: &Database, keys: &[EdgeKey]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| delete_edge_rows_by_key(rows, keys))
}

/// `delete_file_rows`: remove everything a file contributed, for a sync.
pub fn delete_file_rows(db: &Database, path: &str) -> Result<usize, StoreError> {
    db.write_transaction(|rows| delete_rows_of_file(rows, path))
}

/// Delete the `project_metadata` row for `key` on `rows`; nothing changes when there is none. It opens no
/// transaction, writes no revision and checks no writer; callers do.
pub fn delete_metadata(rows: &dyn RowStore, key: &str) -> Result<(), StoreError> {
    rows.delete("project_metadata", &text_eq("project_metadata", "key", key)).map(|_| ()).map_err(StoreError::Kit)
}
