use crate::row::{read::integer, ColumnSource, KitRow, RowError, SqlValue};

pub(super) fn optional_number<T: TryFrom<i64>>(
    row: &KitRow, column: &'static str,
) -> Result<Option<T>, RowError> {
    match row.column(column) {
        Some(SqlValue::Null) => Ok(None),
        _ => integer(row, column).map(Some),
    }
}
