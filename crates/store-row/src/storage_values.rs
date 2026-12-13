//! `storage_values`: the columns a `*_to_columns` function gives, as the values PersistenceKit writes.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::sql_value::SqlValue;

/// `columns` as the map `RowStore::insert` and `upsert` take. Every store column is declared `Int` or `Text`
/// (or `Float`, which no column uses yet), so each value maps to the Kit value of the same storage class: NULL to
/// `Null`, an integer to `Int`, a real to `Float`, text to `Text`.
pub fn storage_values(columns: Vec<(&'static str, SqlValue)>) -> BTreeMap<String, TypedValue> {
    columns
        .into_iter()
        .map(|(name, value)| {
            let value = match value {
                SqlValue::Null => TypedValue::Null,
                SqlValue::Integer(number) => TypedValue::Int(number),
                SqlValue::Real(number) => TypedValue::Float(number),
                SqlValue::Text(text) => TypedValue::Text(text),
            };
            (name.to_string(), value)
        })
        .collect()
}
