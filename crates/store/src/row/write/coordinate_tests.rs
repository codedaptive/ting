// codechi:test zit
//! `coordinate`: a set coordinate is its number, an absent one is -1.

use super::coordinate::coordinate;
use crate::row::SqlValue;

#[test]
fn a_set_coordinate_is_its_number_and_an_absent_one_is_minus_one() {
    assert_eq!(coordinate(Some(0)), SqlValue::Integer(0));
    assert_eq!(coordinate(Some(u32::MAX)), SqlValue::Integer(4_294_967_295));
    assert_eq!(coordinate(None), SqlValue::Integer(-1));
}
