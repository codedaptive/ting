// codechi:test zut
use super::pair_brackets::pair_brackets;

#[test]
fn brackets_pair_innermost_first() {
    let close = pair_brackets("f(a[0], { b })");
    assert_eq!(close.get(&1), Some(&13));
    assert_eq!(close.get(&3), Some(&5));
    assert_eq!(close.get(&8), Some(&12));
}

#[test]
fn a_stray_closer_closes_nothing_and_an_unclosed_opener_is_left_out() {
    let close = pair_brackets("( ] ) {");
    assert_eq!(close.get(&0), Some(&4));
    assert_eq!(close.get(&6), None);
}
