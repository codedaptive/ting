use std::collections::HashMap;

use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn extends_both_directions() {
    for (pair, forward, reverse) in [
        ((5, 2), HashMap::from([(4, 9), (5, 2)]), std::collections::BTreeMap::from([(9, 4), (2, 5)])),
        ((4, 3), HashMap::from([(4, 3)]), std::collections::BTreeMap::from([(3, 4)])),
        ((7, 9), HashMap::from([(7, 9)]), std::collections::BTreeMap::from([(9, 7)])),
    ] {
        let mut shadow = shadow().with_in_place(HashMap::from([(4, 9)]));
        shadow.extend_in_place([pair]);
        assert_eq!(shadow.in_place, forward, "{pair:?}");
        assert_eq!(shadow.in_place_by_base, reverse, "{pair:?}");
    }
}
