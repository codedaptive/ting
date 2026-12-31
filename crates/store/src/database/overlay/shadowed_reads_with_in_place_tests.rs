// codechi:test zit
use std::collections::HashMap;

use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn sets_in_place_and_keeps_every_other_part() {
    let shadow = shadow().with_in_place(HashMap::from([(4, 9), (5, 2)]));
    assert_eq!(shadow.in_place, HashMap::from([(4, 9), (5, 2)]));
    assert_eq!(shadow.in_place_by_base, std::collections::BTreeMap::from([(9, 4), (2, 5)]));
    assert!(shadow.hides_path("gone.ts"));
    assert!(shadow.hides_node("gone"));
    assert!(shadow.replaces_node("moved"));
    assert_eq!(shadow.edge_overrides.len(), 1);
    assert_eq!(shadow.reference_overrides.len(), 1);
}

#[test]
fn replaces_an_earlier_in_place_map() {
    let shadow = shadow().with_in_place(HashMap::from([(1, 1)])).with_in_place(HashMap::from([(7, 3)]));
    assert_eq!(shadow.in_place, HashMap::from([(7, 3)]));
    assert_eq!(shadow.in_place_by_base, std::collections::BTreeMap::from([(3, 7)]));
}
