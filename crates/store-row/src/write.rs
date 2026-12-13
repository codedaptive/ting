use crate::RowError;
use crate::SqlValue;
use crate::ABSENT_COORDINATE;
use serde::Serialize;

/// `value` as an integer, or `ABSENT_COORDINATE` for `None`.
pub(crate) fn coordinate(value: Option<u32>) -> SqlValue {
    SqlValue::Integer(value.map_or(ABSENT_COORDINATE, i64::from))
}

/// 1 when `value` is `Some(true)`, else 0 (the fork's `x ? 1 : 0`, which writes an unset flag as 0).
pub(crate) fn flag(value: Option<bool>) -> SqlValue {
    SqlValue::Integer(i64::from(value == Some(true)))
}

/// `value` as an integer value.
pub(crate) fn integer(value: impl Into<i64>) -> SqlValue {
    SqlValue::Integer(value.into())
}

/// `value` as compact JSON text, or NULL for `None` (the fork's `x ? JSON.stringify(x) : null`). An empty list is
/// truthy in JavaScript, so it is written as `[]`, not NULL. Object keys keep their order (serde_json
/// `preserve_order`). A value serde cannot encode is `RowError::Unencodable` naming `column`; the shared types
/// written here (string lists, JSON objects, extraction errors) always encode.
pub(crate) fn json<T: Serialize + ?Sized>(column: &'static str, value: Option<&T>) -> Result<SqlValue, RowError> {
    match value {
        None => Ok(SqlValue::Null),
        Some(value) => serde_json::to_string(value)
            .map(SqlValue::Text)
            .map_err(|error| RowError::Unencodable { column, reason: error.to_string() }),
    }
}

/// `value` as text, or NULL for `None` (the fork's `x ?? null`). An empty string stays an empty string.
pub(crate) fn optional_text(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}

/// `value` as a text value.
pub(crate) fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}
