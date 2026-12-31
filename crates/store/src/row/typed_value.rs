use persistence_kit::TypedValue;

use super::sql_value::SqlValue;

pub fn typed_value(value: SqlValue) -> TypedValue {
    match value {
        SqlValue::Null => TypedValue::Null,
        SqlValue::Integer(n) => TypedValue::Int(n),
        SqlValue::Real(n) => TypedValue::Float(n),
        SqlValue::Text(s) => TypedValue::Text(s),
    }
}
