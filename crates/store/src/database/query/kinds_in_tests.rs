// codechi:test zut
//! `kinds_in`: no kinds is every kind.

use persistence_kit::StoragePredicate;

use ::shared::EdgeKind;
use crate::database::query::kinds_in::kinds_in;

#[test]
fn no_kinds_is_no_filter_and_kinds_are_their_text() {
    assert!(kinds_in("edges", &[]).is_none());
    match kinds_in("edges", &[EdgeKind::Calls]) {
        Some(StoragePredicate::In(column, values)) => {
            assert_eq!(column.name, "kind");
            assert_eq!(values, [persistence_kit::TypedValue::Text("calls".into())]);
        }
        other => panic!("{other:?}"),
    }
}
