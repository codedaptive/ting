// codechi:test zut
//! `SqlValue`: the four storage classes compare by class and value.

use super::SqlValue;

#[test]
fn values_of_different_classes_differ() {
    assert_ne!(SqlValue::Integer(1), SqlValue::Real(1.0));
    assert_ne!(SqlValue::Text("1".into()), SqlValue::Integer(1));
    assert_ne!(SqlValue::Text(String::new()), SqlValue::Null);
    assert_eq!(SqlValue::Real(0.5).clone(), SqlValue::Real(0.5));
}
