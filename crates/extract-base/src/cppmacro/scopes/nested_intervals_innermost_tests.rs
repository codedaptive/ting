// codechi:test zit
use super::NestedIntervals;

#[test]
fn climbs_out_of_intervals_closed_before_the_offset() {
    // (0, 100) holds (10, 20), which holds (12, 18).
    let n = NestedIntervals {
        opens: vec![0, 10, 12],
        closes: vec![100, 20, 18],
        parents: vec![None, Some(0), Some(1)],
        values: vec![(); 3],
    };
    assert_eq!(n.innermost(15), Some(2));
    assert_eq!(n.innermost(19), Some(1));
    assert_eq!(n.innermost(20), Some(0));
    assert_eq!(n.innermost(0), None);
    assert_eq!(n.innermost(100), None);
}
