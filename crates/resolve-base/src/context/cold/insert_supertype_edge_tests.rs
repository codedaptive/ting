use super::{cold_context_tests::edge, insert_supertype_edge::insert_supertype_edge};
use ::shared::EdgeKind::{Extends, Implements};
use std::collections::HashMap;
#[test]
fn sorted_unique_edge_keys() {
    let mut map = HashMap::new();
    for (kind, target, line, column, added) in [
        (Implements, "a", None, None, true),
        (Extends, "z", None, None, true),
        (Extends, "a", Some(3), Some(1), true),
        (Extends, "a", Some(2), Some(4), true),
        (Extends, "a", Some(2), None, true),
        (Extends, "a", Some(2), Some(4), false),
    ] {
        let mut e = edge(kind, target);
        e.line = line;
        e.column = column;
        assert_eq!(insert_supertype_edge(&mut map, &e), added);
    }
    assert_eq!(
        map["child"]
            .iter()
            .map(|e| (e.kind, e.target.as_str(), e.line, e.column))
            .collect::<Vec<_>>(),
        [
            (Extends, "a", Some(2), None),
            (Extends, "a", Some(2), Some(4)),
            (Extends, "a", Some(3), Some(1)),
            (Extends, "z", None, None),
            (Implements, "a", None, None)
        ]
    );
}
