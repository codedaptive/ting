// codechi:test zut
//! `prerequisite_kinds_term`: the optional prerequisite-kind predicate.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::query::prerequisite_kinds_term::prerequisite_kinds_term;

fn prerequisite_in() -> StoragePredicate {
    StoragePredicate::In(
        Column::new("unresolved_refs", "reference_kind"),
        vec![
            TypedValue::Text("imports".into()),
            TypedValue::Text("extends".into()),
            TypedValue::Text("implements".into()),
        ],
    )
}

#[test]
fn none_gives_no_predicate() {
    assert!(prerequisite_kinds_term(None).is_none());
}

#[test]
fn true_selects_the_prerequisite_kinds() {
    let actual = prerequisite_kinds_term(Some(true));
    assert_eq!(format!("{actual:?}"), format!("{:?}", Some(prerequisite_in())));
}

#[test]
fn false_excludes_the_prerequisite_kinds() {
    let actual = prerequisite_kinds_term(Some(false));
    let expected = Some(StoragePredicate::Not(Box::new(prerequisite_in())));
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
}
