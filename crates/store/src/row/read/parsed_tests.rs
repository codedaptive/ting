// codechi:test zit
//! `parsed`.

use super::parsed;
use ::shared::NodeKind;
use crate::row::RowError;
use crate::row::SqlValue;

#[test]
fn a_known_name_is_its_variant_and_an_unknown_one_is_an_error() {
    let row = vec![
        ("k", SqlValue::Text("method".into())),
        ("u", SqlValue::Text("gizmo".into())),
    ];
    assert_eq!(
        parsed::<NodeKind, _>(row.as_slice(), "k"),
        Ok(NodeKind::Method)
    );
    assert_eq!(
        parsed::<NodeKind, _>(row.as_slice(), "u"),
        Err(RowError::UnknownValue {
            column: "u",
            value: "gizmo".into()
        })
    );
}
