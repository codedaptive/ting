//! `SqlValue`: one column value, as SQLite stores it.

/// A column value: SQLite's storage classes. BLOB is left out because no store column holds one.
#[derive(Debug, Clone, PartialEq)]
pub enum SqlValue {
    /// SQL NULL.
    Null,
    /// A 64-bit signed integer.
    Integer(i64),
    /// A 64-bit float.
    Real(f64),
    /// UTF-8 text.
    Text(String),
}
