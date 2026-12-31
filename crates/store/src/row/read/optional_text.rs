//! `optional_text`: an optional text column.

use super::text::text;
use crate::row::ColumnSource;
use crate::row::RowError;
use crate::row::SqlValue;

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
