// codechi:test zit
//! `required`.

use super::required::required;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn a_present_column_is_returned_and_an_absent_one_is_an_error() {
    let row = vec![("c", SqlValue::Null)];
    assert_eq!(required(row.as_slice(), "c"), Ok(&SqlValue::Null));
    assert_eq!(
        required(row.as_slice(), "d"),
        Err(RowError::MissingColumn { column: "d" })
    );
}
