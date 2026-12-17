// codechi:test zit
//! `storage_values`: each storage class becomes the Kit value of the same class.

use persistence_kit::TypedValue;

use super::{storage_values, SqlValue};

#[test]
fn each_value_keeps_its_storage_class_and_name() {
    let values = storage_values(vec![
        ("a", SqlValue::Null),
        ("b", SqlValue::Integer(-1)),
        ("c", SqlValue::Real(0.5)),
        ("d", SqlValue::Text(String::new())),
    ]);
    assert_eq!(values.len(), 4);
    assert_eq!(values["a"], TypedValue::Null);
    assert_eq!(values["b"], TypedValue::Int(-1));
    assert_eq!(values["c"], TypedValue::Float(0.5));
    assert_eq!(values["d"], TypedValue::Text(String::new()));
}
