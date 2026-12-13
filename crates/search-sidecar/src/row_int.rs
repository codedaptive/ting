//! `row_int`: one integer column of a sidecar row.

use persistence_kit::{StorageRow, TypedValue};

/// The `column` of `row` as an integer. The sidecar writes every integer column as `Int`, so anything else is a
/// file this code did not write, reported by `table` and `column`.
pub fn row_int(row: &StorageRow, table: &str, column: &str) -> Result<i64, String> {
    match row.get(column) {
        Some(TypedValue::Int(value)) => Ok(*value),
        other => Err(format!(
            "search sidecar: {table}.{column} is {other:?}, not an integer"
        )),
    }
}

/// The `column` of `row` as text. The sidecar writes every text column as `Text`, so anything else is a file this
/// code did not write, reported by `table` and `column`.
pub fn row_text(row: &StorageRow, table: &str, column: &str) -> Result<String, String> {
    match row.get(column) {
        Some(TypedValue::Text(value)) => Ok(value.clone()),
        other => Err(format!(
            "search sidecar: {table}.{column} is {other:?}, not text"
        )),
    }
}
