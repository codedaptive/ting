// codechi:test zit
//! `optional_integer`.

use super::optional_integer;
use crate::row::SqlValue;

#[test]
fn absent_and_null_are_none_and_zero_is_kept() {
    let row = vec![("c", SqlValue::Null), ("z", SqlValue::Integer(0))];
    assert_eq!(optional_integer::<u32, _>(row.as_slice(), "c"), Ok(None));
    assert_eq!(
        optional_integer::<u32, _>(row.as_slice(), "missing"),
        Ok(None)
    );
    assert_eq!(optional_integer::<u32, _>(row.as_slice(), "z"), Ok(Some(0)));
}
