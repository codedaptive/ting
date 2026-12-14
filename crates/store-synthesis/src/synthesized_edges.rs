use graph_synthesis::is_synthesized;
use persistence_kit::Column;
use persistence_kit::RowStore;
use persistence_kit::StoragePredicate;
use persistence_kit::StorageRow;
use persistence_kit::TypedValue;
use store_connection::Database;
use store_kit::StoreError;
use store_query::text_eq;

/// The `columns` of every edge whose metadata `is_synthesized`, in no particular order; `columns` must name
/// `metadata`. The query reads only rows whose metadata text contains `synthesizedBy` (a `LIKE`, a superset of the
/// synthesized ones), and `is_synthesized` keeps the edges the fork's `SYNTHESIZED_EDGE` accepts.
pub(crate) fn synthesized_edges(rows: &dyn RowStore, columns: &[&str]) -> Result<Vec<StorageRow>, StoreError> {
    let predicate =
        StoragePredicate::LikePattern(Column::new("edges", "metadata"), "%synthesizedBy%".to_string(), None);
    let found = rows.query_projected("edges", columns, Some(&predicate), &[], None, None).map_err(StoreError::Kit)?;
    Ok(found
        .into_iter()
        .filter(|row| match row.get("metadata") {
            Some(TypedValue::Text(text)) => is_synthesized(serde_json::from_str(text).ok().as_ref()),
            _ => false,
        })
        .collect())
}

/// `was_synthesis_input`: whether the last synthesis read a file.
pub fn was_synthesis_input(db: &Database, path: &str) -> Result<bool, StoreError> {
    let predicate = text_eq("synthesis_inputs", "file_path", path);
    db.rows().count("synthesis_inputs", Some(&predicate)).map(|found| found > 0).map_err(StoreError::Kit)
}
