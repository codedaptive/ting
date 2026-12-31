// codechi:test zit
//! `optional_parsed`.

use super::optional_parsed;
use ::shared::Visibility;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn null_is_none_a_name_is_its_variant_and_an_unknown_name_is_an_error() {
    let row = vec![
        ("n", SqlValue::Null),
        ("v", SqlValue::Text("private".into())),
        ("u", SqlValue::Text("friend".into())),
    ];
    assert_eq!(
        optional_parsed::<Visibility, _>(row.as_slice(), "n"),
        Ok(None)
    );
    assert_eq!(
        optional_parsed::<Visibility, _>(row.as_slice(), "missing"),
        Ok(None)
    );
    assert_eq!(
        optional_parsed::<Visibility, _>(row.as_slice(), "v"),
        Ok(Some(Visibility::Private))
    );
    assert_eq!(
        optional_parsed::<Visibility, _>(row.as_slice(), "u"),
        Err(RowError::UnknownValue {
            column: "u",
            value: "friend".into()
        })
    );
}
