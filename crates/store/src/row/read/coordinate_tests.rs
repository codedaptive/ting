// codechi:test zit
//! `coordinate`: -1, NULL and a missing column are no coordinate; anything else reads as an integer.

use super::coordinate::coordinate;
use crate::row::RowError;
use crate::row::SqlValue;

fn read(value: SqlValue) -> Result<Option<u32>, RowError> {
    coordinate([("line", value)].as_slice(), "line")
}

#[test]
fn minus_one_null_and_absent_are_no_coordinate() {
    assert_eq!(read(SqlValue::Integer(-1)), Ok(None));
    assert_eq!(read(SqlValue::Null), Ok(None));
    assert_eq!(
        coordinate([("col", SqlValue::Integer(3))].as_slice(), "line"),
        Ok(None)
    );
}

#[test]
fn a_number_is_the_coordinate_and_another_negative_is_out_of_range() {
    assert_eq!(read(SqlValue::Integer(0)), Ok(Some(0)));
    assert_eq!(read(SqlValue::Integer(153)), Ok(Some(153)));
    assert_eq!(
        read(SqlValue::Integer(-2)),
        Err(RowError::OutOfRange {
            column: "line",
            value: -2
        })
    );
    assert!(matches!(
        read(SqlValue::Text("1".into())),
        Err(RowError::WrongType { .. })
    ));
}
