// codechi:test zit
//! `integer`.

use super::integer;
use crate::row::SqlValue;

#[test]
fn integers_widen_to_i64() {
    assert_eq!(integer(-5i64), SqlValue::Integer(-5));
    assert_eq!(integer(u32::MAX), SqlValue::Integer(i64::from(u32::MAX)));
}
