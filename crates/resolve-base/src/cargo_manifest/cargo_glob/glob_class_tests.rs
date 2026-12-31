// codechi:test zut
use super::read_glob_class;

#[test]
fn cargo_glob_raw_classes_keep_their_negation_and_end_position() {
    let class = read_glob_class(&[94, 97, 93], 0, false).unwrap();
    assert!(class.negated && class.closed && class.valid);
    assert_eq!(class.end, 2);
    assert_eq!(class.ranges, [(97, 97)]);
}
