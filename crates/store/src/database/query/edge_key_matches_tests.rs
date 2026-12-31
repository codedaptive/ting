// codechi:test zut
use persistence_kit::{StoragePredicate, TypedValue};
use shared::EdgeKind;

use super::edge_key_matches::edge_key_matches;
use crate::EdgeKey;

#[test]
fn edge_key_coordinates_distinguish_missing_from_zero() {
    for (line, col, expected) in [(None, Some(0), [-1, 0]), (Some(8), None, [8, -1])] {
        let key = EdgeKey {
            source: "a".into(),
            target: "b".into(),
            kind: EdgeKind::Calls,
            line,
            col,
        };
        let StoragePredicate::And(terms) = edge_key_matches(&key) else {
            panic!("expected a compound edge key");
        };
        for (name, value) in ["line", "col"].into_iter().zip(expected) {
            assert!(terms.iter().any(|term| matches!(term,
                StoragePredicate::Eq(column, TypedValue::Int(n)) if column.name == name && *n == value
            )), "{key:?}: {name}");
        }
    }
}
