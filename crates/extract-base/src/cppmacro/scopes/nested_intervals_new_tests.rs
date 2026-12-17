// codechi:test zit
use super::NestedIntervals;

#[test]
fn starts_empty() {
    let n: NestedIntervals<bool> = NestedIntervals::new();
    assert!(n.opens.is_empty() && n.closes.is_empty() && n.parents.is_empty() && n.values.is_empty());
}
