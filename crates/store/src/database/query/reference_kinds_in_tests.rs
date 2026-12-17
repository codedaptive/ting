// codechi:test rit
//! `reference_kinds_in`: no kinds give no filter; kinds give their text forms.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use crate::database::query::reference_kinds_in::reference_kinds_in;

#[test]
fn no_kinds_give_none() {
    assert!(reference_kinds_in(&[]).is_none());
}

#[test]
fn kinds_give_an_in_of_their_text() {
    let predicate = reference_kinds_in(&[
        ReferenceKind::Edge(EdgeKind::Extends),
        ReferenceKind::FunctionRef,
    ]);
    let expected = StoragePredicate::In(
        Column::new("unresolved_refs", "reference_kind"),
        vec![
            TypedValue::Text("extends".into()),
            TypedValue::Text("function_ref".into()),
        ],
    );
    assert_eq!(format!("{predicate:?}"), format!("{:?}", Some(expected)));
}
