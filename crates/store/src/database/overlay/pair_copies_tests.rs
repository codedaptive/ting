use std::collections::HashMap;

use shared::{EdgeKind, ReferenceKind};

use super::pair_copies::pair_copies;
use crate::ReferenceKey;

#[test]
fn pairs_only_visible_copies_at_the_recorded_ordinal() {
    let key = ReferenceKey {
        from_node_id: "a".into(),
        reference_name: "get".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        col: 2,
    };
    let other = ReferenceKey { line: 2, ..key.clone() };
    let groups = HashMap::from([(key.clone(), vec![Some(7), None, Some(19)])]);
    for (case, copies, hidden, expected) in [
        ("gap", vec![(3, key.clone(), 2), (5, key.clone(), 0)], "b", vec![(3, 19), (5, 7)]),
        ("no id", vec![(1, key.clone(), 1)], "b", vec![]),
        ("past end", vec![(1, key.clone(), 3)], "b", vec![]),
        ("missing key", vec![(1, other, 0)], "b", vec![]),
        ("hidden", vec![(1, key, 0)], "a", vec![]),
    ] {
        assert_eq!(pair_copies(&copies, &groups, |id| id == hidden), expected, "{case}");
    }
}
