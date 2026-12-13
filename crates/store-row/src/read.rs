use crate::ColumnSource;
use crate::RowError;
use crate::SqlValue;
use crate::ABSENT_COORDINATE;
use serde::de::DeserializeOwned;

/// The coordinate in `column`, or `None` when it holds `ABSENT_COORDINATE`, is NULL or is absent. Any other value
/// reads as `integer` reads it, so a different negative number is `RowError::OutOfRange`.
pub(crate) fn coordinate<R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> Result<Option<u32>, RowError> {
    match row.column(column) {
        None | Some(SqlValue::Null) => Ok(None),
        Some(SqlValue::Integer(ABSENT_COORDINATE)) => Ok(None),
        Some(_) => integer(row, column).map(Some),
    }
}

/// True exactly when `column` holds the number 1 (the fork's `row.x === 1`). Absent, NULL, 0, text and any other
/// number are false.
pub(crate) fn flag<R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> bool {
    match row.column(column) {
        Some(SqlValue::Integer(value)) => *value == 1,
        Some(SqlValue::Real(value)) => *value == 1.0,
        _ => false,
    }
}

/// The integer in `column`, converted to the field's type. A value the type cannot hold (a negative line, say) is
/// `RowError::OutOfRange`. Any other storage class, NULL included, is `RowError::WrongType`.
pub(crate) fn integer<T: TryFrom<i64>, R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> Result<T, RowError> {
    match required(row, column)? {
        SqlValue::Integer(value) => T::try_from(*value).map_err(|_| RowError::OutOfRange { column, value: *value }),
        other => Err(RowError::WrongType { column, expected: "integer", found: other.clone() }),
    }
}

/// The value the JSON text in `column` holds (the fork's `row.x ? safeJsonParse(row.x, undefined) : undefined`).
/// Absent, NULL, a non-text value, empty text, text that does not parse and JSON that is not of the field's shape
/// are all `None`.
pub(crate) fn json<T: DeserializeOwned, R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> Option<T> {
    match row.column(column) {
        Some(SqlValue::Text(value)) if !value.is_empty() => serde_json::from_str(value).ok(),
        _ => None,
    }
}

/// The integer in `column`, or `None` when the column is absent or NULL (the fork's `row.x ?? undefined`).
pub(crate) fn optional_integer<T: TryFrom<i64>, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<T>, RowError> {
    match row.column(column) {
        None | Some(SqlValue::Null) => Ok(None),
        Some(_) => integer(row, column).map(Some),
    }
}

pub(crate) use crate::optional::*;
