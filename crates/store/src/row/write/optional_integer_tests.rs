use super::optional_integer;
use crate::row::SqlValue;

#[test]
fn writes_an_integer_or_null() {
    for (value, expected) in [(Some(0_u32), SqlValue::Integer(0)), (None, SqlValue::Null)] {
        assert_eq!(optional_integer(value), expected, "{value:?}");
    }
}
