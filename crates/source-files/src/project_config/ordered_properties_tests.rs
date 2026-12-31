// codechi:test zut
use super::ordered_properties::ordered_properties;

#[test]
fn canonical_indices_sort_before_ordinary_keys_and_duplicate_values_do_not_move_keys() {
    let properties: Vec<_> = [
        ("zeta", 0), ("10", 1), ("2", 2), ("0", 3), ("4294967294", 4),
        ("4294967295", 5), ("01", 6), ("-0", 7), ("1.0", 8), ("", 9),
        ("999999999999999999999999999", 10), ("zeta", 11), ("2", 12),
    ].into_iter().map(|(key, index)| (key.encode_utf16().collect(), index)).collect();
    assert_eq!(ordered_properties(&properties).into_iter().map(|(key, value)| (String::from_utf16_lossy(key), value)).collect::<Vec<_>>(), [
        ("0", 3), ("2", 12), ("10", 1), ("4294967294", 4), ("zeta", 11),
        ("4294967295", 5), ("01", 6), ("-0", 7), ("1.0", 8), ("", 9),
        ("999999999999999999999999999", 10),
    ].into_iter().map(|(key, value)| (key.to_string(), value)).collect::<Vec<_>>());
}

#[test]
fn lone_surrogate_keys_remain_distinct_and_duplicates_use_utf16_equality() {
    let properties = vec![(vec![0xd800], 0), (vec![0xfffd], 1), (vec![0xd800], 2)];
    assert_eq!(ordered_properties(&properties), vec![(&[0xd800][..], 2), (&[0xfffd][..], 1)]);
}
