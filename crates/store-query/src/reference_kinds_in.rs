use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::ReferenceKind;
use std::collections::BTreeMap;
use store_kit::StoreError;
use store_row::RowError;
use store_row::SqlValue;

/// `unresolved_refs.reference_kind IN (kinds)`, or `None` for no kinds. Unlike `kinds_in` for edges, no kinds means
/// no rows, not every kind (the fork's reference readers return nothing for an empty `kinds`): callers return empty
/// on `None`.
pub fn reference_kinds_in(kinds: &[ReferenceKind]) -> Option<StoragePredicate> {
    if kinds.is_empty() {
        return None;
    }
    let values = kinds.iter().map(|k| TypedValue::Text(k.as_str().to_string())).collect();
    Some(StoragePredicate::In(Column::new("unresolved_refs", "reference_kind"), values))
}

/// A required text column, borrowed so selecting ids and matching names need not copy row values.
pub fn text_column<'a>(row: &'a BTreeMap<String, SqlValue>, column: &'static str) -> Result<&'a str, StoreError> {
    match row.get(column) {
        Some(SqlValue::Text(value)) => Ok(value),
        found => Err(StoreError::Row(RowError::WrongType {
            column,
            expected: "text",
            found: found.cloned().unwrap_or(SqlValue::Null),
        })),
    }
}

/// `table.column = value`.
pub fn text_eq(table: &str, column: &str, value: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, column), TypedValue::Text(value.to_string()))
}

/// The most values one `IN` binds. SQLite (3.39, as the Kit links it) allows 32,766 parameters per statement; the
/// rest of the margin leaves room for the other terms a predicate binds.
pub const IN_CHUNK: usize = 30_000;

/// One `table.column IN (...)` per chunk of at most `IN_CHUNK` of `values`, after dropping repeats. No values give
/// no predicates.
pub fn text_in_chunks(table: &str, column: &str, values: &[&str]) -> Vec<StoragePredicate> {
    let mut unique: Vec<&str> = values.to_vec();
    unique.sort_unstable();
    unique.dedup();
    unique
        .chunks(IN_CHUNK)
        .map(|chunk| {
            let values = chunk.iter().map(|v| TypedValue::Text(v.to_string())).collect();
            StoragePredicate::In(Column::new(table, column), values)
        })
        .collect()
}
