use crate::ColumnSource;
use crate::RowError;
use crate::SqlValue;

use std::str::FromStr;

/// The variant the text in `column` names, or `None` when the column is absent or NULL. A name the enum does not
/// know is `RowError::UnknownValue`.
pub(crate) fn optional_parsed<T: FromStr, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<T>, RowError> {
    match optional_text(row, column)? {
        None => Ok(None),
        Some(value) => value.parse().map(Some).map_err(|_| RowError::UnknownValue { column, value }),
    }
}

/// The text in `column`, or `None` when the column is absent or NULL (the fork's `row.x ?? undefined`). An empty
/// string stays an empty string.
pub(crate) fn optional_text<R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<String>, RowError> {
    match row.column(column) {
        None | Some(SqlValue::Null) => Ok(None),
        Some(_) => text(row, column).map(Some),
    }
}

/// The variant the text in `column` names. A name the enum does not know is `RowError::UnknownValue`; the fork
/// casts it through unchecked, which a Rust enum cannot hold.
pub(crate) fn parsed<T: FromStr, R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> Result<T, RowError> {
    let value = text(row, column)?;
    value.parse().map_err(|_| RowError::UnknownValue { column, value })
}

/// The value of `column`, or `RowError::MissingColumn` when the row has no such column.
pub(super) fn required<'r, R: ColumnSource + ?Sized>(
    row: &'r R,
    column: &'static str,
) -> Result<&'r SqlValue, RowError> {
    row.column(column).ok_or(RowError::MissingColumn { column })
}

/// The text in `column`. Any other storage class, NULL included, is `RowError::WrongType`.
pub(crate) fn text<R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> Result<String, RowError> {
    match required(row, column)? {
        SqlValue::Text(value) => Ok(value.clone()),
        other => Err(RowError::WrongType { column, expected: "text", found: other.clone() }),
    }
}
