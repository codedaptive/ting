// codechi:test zut

use super::read_identity::parse_membership;
use crate::row::RowError;

#[test]
fn zut_sparse_membership_requires_an_array_of_strings() {
    assert_eq!(parse_membership("[]".into()), Ok(Vec::new()));
    for value in ["[", "null", "{}", "[1]"] {
        assert_eq!(
            parse_membership(value.into()),
            Err(RowError::UnknownValue {
                column: "sparse_membership",
                value: value.into(),
            }),
            "{value}"
        );
    }
}
