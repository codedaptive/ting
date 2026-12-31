// codechi:test zit
//! `flag`.

use super::flag;
use crate::row::SqlValue;

#[test]
fn a_flag_is_the_number_one() {
    let truths = [
        (SqlValue::Integer(1), true),
        (SqlValue::Real(1.0), true),
        (SqlValue::Text("1".into()), false),
        (SqlValue::Integer(0), false),
        (SqlValue::Integer(2), false),
        (SqlValue::Null, false),
    ];
    for (value, expected) in truths {
        let row = vec![("c", value.clone())];
        assert_eq!(flag(row.as_slice(), "c"), expected, "{value:?}");
    }
    assert!(!flag(Vec::<(&str, SqlValue)>::new().as_slice(), "missing"));
}
