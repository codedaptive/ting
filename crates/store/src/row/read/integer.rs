//! `integer`: a required integer column.

use super::required::required;
use crate::row::ColumnSource;
use crate::row::RowError;
use crate::row::SqlValue;

/// The integer in `column`, converted to the field's type. A value the type cannot hold (a negative line, say) is
/// `RowError::OutOfRange`. Any other storage class, NULL included, is `RowError::WrongType`.
pub(crate) fn integer<T: TryFrom<i64>, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<T, RowError> {
    match required(row, column)? {
        SqlValue::Integer(value) => T::try_from(*value).map_err(|_| RowError::OutOfRange {
            column,
            value: *value,
        }),
        other => Err(RowError::WrongType {
            column,
            expected: "integer",
            found: other.clone(),
        }),
    }
}
