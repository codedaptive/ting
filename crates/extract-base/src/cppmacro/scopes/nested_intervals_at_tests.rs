// codechi:test zit
use super::NestedIntervals;

#[test]
fn gives_the_holding_values_outermost_first() {
    let mut n = NestedIntervals::new();
    n.add(0, 100, "a");
    n.add(10, 20, "b");
    n.add(12, 18, "c");
    n.add(30, 40, "d");
    assert_eq!(n.at(15), vec!["a", "b", "c"]);
    assert_eq!(n.at(25), vec!["a"]);
    assert_eq!(n.at(35), vec!["a", "d"]);
    // The bounds themselves are outside.
    assert_eq!(n.at(10), vec!["a"]);
    assert_eq!(n.at(20), vec!["a"]);
    assert!(n.at(100).is_empty());
}
