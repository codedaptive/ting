// codechi:test zit
//! `integer`.

use super::integer;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn an_integer_is_converted_to_the_fields_type() {
    let row = vec![("c", SqlValue::Integer(7))];
    assert_eq!(integer::<u32, _>(row.as_slice(), "c"), Ok(7));
    assert_eq!(integer::<i64, _>(row.as_slice(), "c"), Ok(7));
}

#[test]
fn a_value_out_of_range_or_of_another_class_is_an_error() {
    let too_big = i64::from(u32::MAX) + 1;
    let row = vec![("c", SqlValue::Integer(too_big))];
    assert_eq!(
        integer::<u32, _>(row.as_slice(), "c"),
        Err(RowError::OutOfRange {
            column: "c",
            value: too_big
        })
    );
    let row = vec![("c", SqlValue::Real(1.5))];
    assert_eq!(
        integer::<u32, _>(row.as_slice(), "c"),
        Err(RowError::WrongType {
            column: "c",
            expected: "integer",
            found: SqlValue::Real(1.5)
        })
    );
}
