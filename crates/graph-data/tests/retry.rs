use graph_data::{receiver_name, retryable_ids};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn independent_limits() {
    assert!(retryable_ids(&Default::default(), 0, 0).is_empty());
    let groups = [
        BTreeMap::from([("run".into(), vec![1]), ("module:x".into(), vec![2, 3])]),
        BTreeMap::from([("run".into(), vec![2])]),
        BTreeMap::from([("run".into(), vec![3])]),
    ];
    assert!(retryable_ids(&groups, 0, 0).is_empty());
    assert_eq!(retryable_ids(&groups, 1, 1), BTreeSet::from([2]));
    assert_eq!(retryable_ids(&groups, 0, 2), BTreeSet::from([2, 3]));
    assert_eq!(retryable_ids(&groups, 2, 0), BTreeSet::from([1, 2, 3]));
}

#[test]
fn ascii_receivers() {
    for name in ["_", "$", "a_9", "X$"] {
        assert!(receiver_name(name));
    }
    for name in ["", "0abc", "a.b", "module:a", "á", "a/b"] {
        assert!(!receiver_name(name));
    }
}
