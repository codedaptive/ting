//! `ColumnSource`: a row read from a table, looked up by column name.

use super::sql_value::SqlValue;

/// A row, by column name. The `*_from_row` functions look columns up by name, never by position: a query may
/// select any subset of a table's columns, in any order.
pub trait ColumnSource {
    /// The value of `name`, or `None` when the row has no such column.
    fn column(&self, name: &str) -> Option<&SqlValue>;
}

/// The `(column, value)` pairs the `*_to_columns` functions return, or any row a store builds the same way.
impl<'a> ColumnSource for [(&'a str, SqlValue)] {
    fn column(&self, name: &str) -> Option<&SqlValue> {
        self.iter().find(|(column, _)| *column == name).map(|(_, value)| value)
    }
}

/// A row the store read through PersistenceKit, converted by `sql_row`.
impl ColumnSource for std::collections::BTreeMap<String, SqlValue> {
    fn column(&self, name: &str) -> Option<&SqlValue> {
        self.get(name)
    }
}
