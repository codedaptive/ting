// codechi:test zit
use super::{typed_value, SqlValue};
use persistence_kit::TypedValue;

#[test]
fn preserves_storage_class_and_value() {
    for (input, expected) in [
        (SqlValue::Null, TypedValue::Null),
        (SqlValue::Integer(-7), TypedValue::Int(-7)),
        (SqlValue::Real(0.25), TypedValue::Float(0.25)),
        (SqlValue::Text("alpha".into()), TypedValue::Text("alpha".into())),
    ] {
        assert_eq!(typed_value(input), expected);
    }
}
