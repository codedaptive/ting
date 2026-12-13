//! `KitRow`: a row PersistenceKit read, as the `ColumnSource` the `*_from_row` functions take.

use super::column_source::ColumnSource;
use super::row_error::RowError;
use super::sql_value::SqlValue;
use persistence_kit::{StorageRow, TypedValue};
use std::collections::BTreeMap;

/// A row's `(column, value)` pairs in the Kit's column order: sorted by name and unique, since the Kit's row is a
/// `BTreeMap`. A column is found by binary search over the names.
#[derive(Debug, Clone, PartialEq)]
pub struct KitRow {
    pairs: Vec<(String, SqlValue)>,
}

impl KitRow {
    /// `row` with each value as its SQLite storage class. A reader that skips the Kit's `open` gets `Int` for every
    /// INTEGER and `Text` for every TEXT column; a writer gets the declared types, `Int` and `Text`, the same. A
    /// `Bool` reads as 1 or 0, as the Kit stores it. Any other Kit value (a blob, JSON bytes, a UUID, ...) is
    /// `RowError::Unsupported` for the first such column in name order: no store column holds one, so the file was
    /// not written by this store.
    pub fn from_kit(row: StorageRow) -> Result<KitRow, RowError> {
        let mut pairs = Vec::with_capacity(row.values.len());
        for (column, value) in row.values {
            let value = match value {
                TypedValue::Null => SqlValue::Null,
                TypedValue::Int(number) => SqlValue::Integer(number),
                TypedValue::Bool(flag) => SqlValue::Integer(i64::from(flag)),
                TypedValue::Float(number) => SqlValue::Real(number),
                TypedValue::Text(text) => SqlValue::Text(text),
                other => return Err(RowError::Unsupported { column, found: other.type_description() }),
            };
            pairs.push((column, value));
        }
        Ok(KitRow { pairs })
    }

    /// The row's pairs, in name order.
    pub(crate) fn into_pairs(self) -> Vec<(String, SqlValue)> {
        self.pairs
    }
}

impl ColumnSource for KitRow {
    fn column(&self, name: &str) -> Option<&SqlValue> {
        self.pairs.binary_search_by(|(column, _)| column.as_str().cmp(name)).ok().map(|at| &self.pairs[at].1)
    }
}

/// `row` with each value as its SQLite storage class. A reader that skips the Kit's `open` gets `Int` for every
/// INTEGER and `Text` for every TEXT column; a writer gets the declared types, `Int` and `Text`, the same. A `Bool`
/// reads as 1 or 0, as the Kit stores it. Any other Kit value (a blob, JSON bytes, a UUID, ...) is
/// `RowError::Unsupported`: no store column holds one, so the file was not written by this store.
pub fn sql_row(row: StorageRow) -> Result<BTreeMap<String, SqlValue>, RowError> {
    Ok(KitRow::from_kit(row)?.into_pairs().into_iter().collect())
}
