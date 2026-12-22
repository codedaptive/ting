use std::collections::HashMap;

use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn removes_known_locals_in_both_directions() {
    for (locals, forward, reverse) in [
        ([9, 5], HashMap::from([(4, 9)]), std::collections::BTreeMap::from([(9, 4)])),
        ([4, 5], HashMap::new(), std::collections::BTreeMap::new()),
    ] {
        let mut shadow = shadow().with_in_place(HashMap::from([(4, 9), (5, 2)]));
        shadow.remove_in_place(&locals);
        assert_eq!(shadow.in_place, forward, "{locals:?}");
        assert_eq!(shadow.in_place_by_base, reverse, "{locals:?}");
    }
}
