// codechi:test zit
use super::NestedIntervals;

#[test]
fn records_each_interval_under_the_one_holding_it() {
    let mut n = NestedIntervals::new();
    assert!(n.add(0, 100, 'a'));
    assert!(n.add(10, 20, 'b'));
    assert!(n.add(30, 40, 'c'));
    assert_eq!(n.parents, vec![None, Some(0), Some(0)]);
    assert_eq!(n.values, vec!['a', 'b', 'c']);
}

#[test]
fn refuses_empty_out_of_order_and_crossing_intervals() {
    let mut n = NestedIntervals::new();
    assert!(n.add(10, 20, 1));
    assert!(!n.add(30, 30, 2));
    assert!(!n.add(5, 8, 3));
    assert!(!n.add(10, 15, 4));
    assert!(!n.add(15, 25, 5));
    assert!(n.add(25, 26, 6));
    assert_eq!(n.opens, vec![10, 25]);
}
