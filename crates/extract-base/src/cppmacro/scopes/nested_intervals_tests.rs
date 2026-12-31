// codechi:test zut
use super::NestedIntervals;

#[test]
fn compares_by_its_intervals() {
    let a = NestedIntervals { opens: vec![0], closes: vec![9], parents: vec![None], values: vec!["a"] };
    assert_eq!(a.clone(), a);
    assert_ne!(a, NestedIntervals { values: vec!["b"], ..a.clone() });
}
