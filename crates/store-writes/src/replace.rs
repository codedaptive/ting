use crate::delete_edge_rows;
use crate::delete_edge_rows_by_key;
use crate::delete_reference_rows;
use crate::delete_rows_of_file;
use crate::upsert_metadata;
use crate::write_rows;
use graph_data::EdgeKey;
use graph_data::ReferenceKey;
use graph_data::ReplaceReport;
use graph_data::StoreBatch;
use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::Edge;
use shared_model::UnresolvedReference;
use std::collections::BTreeMap;
use store_connection::Database;
use store_kit::StoreError;
use store_parking::park_reference_rows;
use store_query::text_eq;
use store_row::storage_values;
use store_row::unresolved_reference_to_columns;
use reference_data::member_tail;
use graph_data::ResolveBatchReport;

/// Commit resolved edges, delete resolved references and park failed references together.
pub fn persist_resolve_batch(
    db: &Database,
    edges: &[Edge],
    resolved_row_ids: &[i64],
    failed: &[UnresolvedReference],
) -> Result<ResolveBatchReport, StoreError> {
    db.write_transaction(|rows| {
        let written = write_rows(rows, &StoreBatch { edges, ..StoreBatch::default() })?;
        let deleted = delete_reference_rows(rows, resolved_row_ids)?;
        let parked = park_reference_rows(rows, failed)?;
        Ok(ResolveBatchReport { written, deleted, parked })
    })
}

/// The `unresolved_refs` rows with `key`'s columns, as `unresolved_reference_to_columns` stores them. The table has
/// no unique constraint on them, so this matches every identical duplicate row.
pub fn reference_key_rows(key: &ReferenceKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq("unresolved_refs", "from_node_id", &key.from_node_id),
        text_eq("unresolved_refs", "reference_name", &key.reference_name),
        text_eq("unresolved_refs", "reference_kind", key.reference_kind.as_str()),
        StoragePredicate::Eq(Column::new("unresolved_refs", "line"), TypedValue::Int(i64::from(key.line))),
        StoragePredicate::Eq(Column::new("unresolved_refs", "col"), TypedValue::Int(i64::from(key.col))),
    ])
}

/// `unresolved_reference_to_columns` plus `member_tail`. `id`, `status`, `name_tail` and `module_parked` are left to
/// the database: a new reference is pending and parked under nothing.
pub fn reference_values(reference: &UnresolvedReference) -> Result<BTreeMap<String, TypedValue>, StoreError> {
    let columns = unresolved_reference_to_columns(reference).map_err(StoreError::Row)?;
    let mut values = storage_values(columns);
    values.insert("member_tail".to_string(), TypedValue::Text(member_tail(&reference.reference_name).to_string()));
    Ok(values)
}

/// Replace the edges selected by key with pending references in one transaction.
pub fn replace_edges_by_key_with_references(
    db: &Database,
    edge_keys: &[EdgeKey],
    references: &[UnresolvedReference],
) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let removed = delete_edge_rows_by_key(rows, edge_keys)?;
        for reference in references {
            rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
        }
        Ok(removed)
    })
}

/// `replace_edges_with_references`: turn resolution edges back into pending references, in one transaction.
pub fn replace_edges_with_references(
    db: &Database,
    edge_ids: &[i64],
    references: &[UnresolvedReference],
) -> Result<usize, StoreError> {
    db.write_transaction(|rows| {
        let removed = delete_edge_rows(rows, edge_ids)?;
        for reference in references {
            rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
        }
        Ok(removed)
    })
}

/// `replace_file_rows`: delete files' old rows and write their new ones in one transaction, for a sync.
pub fn replace_file_rows(db: &Database, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
    db.write_transaction(|rows| {
        let mut deleted_nodes = 0;
        for path in paths {
            deleted_nodes += delete_rows_of_file(rows, path)?;
        }
        let written = write_rows(rows, batch)?;
        Ok(ReplaceReport { deleted_nodes, written })
    })
}

/// `set_metadata`: set one project metadata value.
pub fn set_metadata(db: &Database, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
    db.require_writer()?;
    upsert_metadata(db.rows().as_ref(), key, value, updated_at)
}
