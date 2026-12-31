// codechi:test zit
//! `flag`.

use super::flag;
use crate::row::SqlValue;

#[test]
fn a_flag_is_one_only_when_set_true() {
    assert_eq!(flag(Some(true)), SqlValue::Integer(1));
    assert_eq!(flag(Some(false)), SqlValue::Integer(0));
    assert_eq!(flag(None), SqlValue::Integer(0));
}
