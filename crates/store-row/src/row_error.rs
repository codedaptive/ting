//! `RowError`: why a row could not become a value of a shared type, or a value could not become a row.

use std::fmt;

use super::sql_value::SqlValue;

/// A row that does not fit the type it is read as (the fork casts whatever it reads; these are the cases a Rust type
/// cannot hold), or a value that cannot be written as its columns.
#[derive(Debug, Clone, PartialEq)]
pub enum RowError {
    /// A required column is not in the row.
    MissingColumn {
        /// The column.
        column: &'static str,
    },
    /// A column holds a value of the wrong storage class, or NULL where a value is required.
    WrongType {
        /// The column.
        column: &'static str,
        /// The storage class expected (`integer` or `text`).
        expected: &'static str,
        /// The value found.
        found: SqlValue,
    },
    /// An integer column holds a value the field's type cannot hold (a negative line, say).
    OutOfRange {
        /// The column.
        column: &'static str,
        /// The value found.
        value: i64,
    },
    /// A text column holds a name its enum does not know (a node kind, a language, ...).
    UnknownValue {
        /// The column.
        column: &'static str,
        /// The text found.
        value: String,
    },
    /// A column the store read holds a PersistenceKit value no store column is declared to hold (a blob, a UUID,
    /// ...): the file was not written by this store.
    Unsupported {
        /// The column.
        column: String,
        /// The Kit's name for the value's type.
        found: &'static str,
    },
    /// A value could not be encoded as the JSON text its column stores.
    Unencodable {
        /// The column.
        column: &'static str,
        /// serde_json's message.
        reason: String,
    },
}

impl fmt::Display for RowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RowError::MissingColumn { column } => {
                write!(f, "column {column} is missing from the row")
            }
            RowError::WrongType { column, expected, found } => {
                write!(f, "column {column} holds {found:?}, expected {expected}")
            }
            RowError::OutOfRange { column, value } => {
                write!(f, "column {column} holds {value}, out of range")
            }
            RowError::UnknownValue { column, value } => {
                write!(f, "column {column} holds unknown value {value:?}")
            }
            RowError::Unsupported { column, found } => {
                write!(f, "column {column} holds a {found} value, which no store column holds")
            }
            RowError::Unencodable { column, reason } => {
                write!(f, "column {column} cannot be encoded as JSON: {reason}")
            }
        }
    }
}

impl std::error::Error for RowError {}
