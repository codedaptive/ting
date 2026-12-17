use crate::reference_key_rows;
use graph_data::BatchReport;
use graph_data::ReferenceKey;
use persistence_kit::RowStore;
use persistence_kit::StorageError;
use persistence_kit::TypedValue;
use shared_model::Edge;
use store_connection::Database;
use store_kit::StoreError;
use store_parking::reference_ids_in;
use store_query::text_eq;
use store_query::text_in_chunks;
use store_query::IN_CHUNK;
use store_row::edge_to_columns;
use store_row::storage_values;

/// Delete the `unresolved_refs` rows whose row id is in `row_ids` on `rows` (the caller's transaction), one
/// `DELETE ... WHERE id IN (...)` per `IN_CHUNK` ids in the order given. Returns the number of rows removed: an
/// unknown id removes nothing, and a repeated id counts once. `Store::delete_references_by_row_id` and
/// `Store::persist_resolve_batch` run it, on one index and, with overlay row ids, on an overlay.
pub fn delete_reference_rows(rows: &dyn RowStore, row_ids: &[i64]) -> Result<usize, StoreError> {
    let mut removed = 0;
    for chunk in row_ids.chunks(IN_CHUNK) {
        removed += rows.delete("unresolved_refs", &reference_ids_in(chunk)).map_err(StoreError::Kit)?;
    }
    Ok(removed)
}

/// `delete_references_by_key`: remove references named by their identifying columns.
pub fn delete_references_by_key(db: &Database, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let mut removed = 0;
        for key in keys {
            removed += rows.delete("unresolved_refs", &reference_key_rows(key)).map_err(StoreError::Kit)?;
        }
        Ok(removed)
    })
}

/// `delete_references_by_row_id`: remove the references a resolution pass processed, by row id.
pub fn delete_references_by_row_id(db: &Database, row_ids: &[i64]) -> Result<usize, StoreError> {
    db.write_transaction(|rows| delete_reference_rows(rows, row_ids))
}

/// Delete the file at `path` and everything that hangs off its nodes, on `rows` (the caller's transaction): edges
/// from or to them, references from them, the nodes and their BM25 counts (`search_lengths` by `file_path`,
/// `search_terms` by node id, which its primary key `(node_id, term)` serves: every count row belongs to a node of
/// its file, so the node ids reach the same rows), the file record. The fork gets the same from `ON DELETE CASCADE`,
/// which PersistenceKit cannot declare. Deleting the file record also removes the file's `synthesis_inputs` row, by
/// that table's own `ON DELETE CASCADE`. Returns the number of nodes deleted; a path with nothing stored deletes
/// nothing and returns 0. `Store::delete_file_rows` and `Store::replace_file_rows` run it.
pub fn delete_rows_of_file(rows: &dyn RowStore, path: &str) -> Result<usize, StoreError> {
    let ids = node_ids_of_file(rows, path)?;
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    for (table, column) in
        [("edges", "source"), ("edges", "target"), ("unresolved_refs", "from_node_id"), ("search_terms", "node_id")]
    {
        for predicate in text_in_chunks(table, column, &ids) {
            rows.delete(table, &predicate).map_err(StoreError::Kit)?;
        }
    }
    rows.delete("search_lengths", &text_eq("search_lengths", "file_path", path)).map_err(StoreError::Kit)?;
    let deleted = rows.delete("nodes", &text_eq("nodes", "file_path", path)).map_err(StoreError::Kit)?;
    rows.delete("files", &text_eq("files", "path", path)).map_err(StoreError::Kit)?;
    Ok(deleted)
}

/// The ids of the nodes in `path`, read with only the `id` column.
fn node_ids_of_file(rows: &dyn RowStore, path: &str) -> Result<Vec<String>, StoreError> {
    let predicate = text_eq("nodes", "file_path", path);
    let found = rows.query_projected("nodes", &["id"], Some(&predicate), &[], None, None).map_err(StoreError::Kit)?;
    Ok(found
        .into_iter()
        .filter_map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect())
}

/// Insert each edge, counting into `report`. An edge the table's unique constraint already holds (same source,
/// target, kind, line and column) is counted in `duplicate_edges` and the stored one kept, as the fork's
/// `INSERT OR IGNORE` keeps the first. Inside the caller's transaction: a failed insert undoes only itself.
pub fn insert_edges(rows: &dyn RowStore, edges: &[Edge], report: &mut BatchReport) -> Result<(), StoreError> {
    for edge in edges {
        let values = storage_values(edge_to_columns(edge).map_err(StoreError::Row)?);
        match rows.insert("edges", values) {
            Ok(_) => report.edges += 1,
            Err(StorageError::DuplicateKey { .. }) => report.duplicate_edges += 1,
            Err(err) => return Err(StoreError::Kit(err)),
        }
    }
    Ok(())
}
