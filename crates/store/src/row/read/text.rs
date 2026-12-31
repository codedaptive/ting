//! `text`: a required text column.

use super::required::required;
use crate::row::ColumnSource;
use crate::row::RowError;
use crate::row::SqlValue;

/// The text in `column`. Any other storage class, NULL included, is `RowError::WrongType`.
pub(crate) fn text<R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<String, RowError> {
    match required(row, column)? {
        SqlValue::Text(value) => Ok(value.clone()),
        other => Err(RowError::WrongType {
            column,
            expected: "text",
            found: other.clone(),
        }),
    }
}
