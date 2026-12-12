use super::integer::integer;
use crate::row::SqlValue;

pub(in crate::row) fn optional_integer(value: Option<impl Into<i64>>) -> SqlValue {
    value.map_or(SqlValue::Null, integer)
}
