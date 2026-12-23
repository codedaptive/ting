// codechi:test zit
mod integration {
    use std::collections::{HashMap, HashSet};

    use super::super::overlay_fixture_tests::fixture;
    use super::super::patch_in_place::patch_in_place;
    use super::super::written_keys::WrittenKeys;
    use crate::database::test_store::reference;
    use crate::ReferenceKey;

    #[test]
    fn patch_in_place_refreshes_copies_for_each_dependency_and_leaves_other_pairs_alone() {
        let f = fixture("patch-in-place");
        let mut shadow = f.layer.unpinned_shadow().unwrap();
        shadow.in_place = HashMap::from([(7, 8), (9, 10)]);
        let mut keys = WrittenKeys {
            removed_rows: HashSet::from([7]),
            from_node_ids: HashSet::from(["b1".into()]),
            ..Default::default()
        };
        let patch = |shadow, keys: &WrittenKeys, nodes: &HashSet<String>| {
            patch_in_place(&f.layer.overlay, &*f.layer.base, shadow, keys, nodes).unwrap()
        };
        shadow = patch(shadow, &keys, &HashSet::new());
        assert_eq!(shadow.in_place, HashMap::from([(1, 2), (9, 10)]));
        shadow.node_ids.insert("b1".into());
        shadow = patch(shadow, &WrittenKeys::default(), &keys.from_node_ids);
        assert_eq!(shadow.in_place, HashMap::from([(9, 10)]));
        shadow.node_ids.clear();
        keys.from_node_ids.clear();
        keys.reference_keys.insert(ReferenceKey::from(&reference("b1", "replace", "b.ts")));
        shadow = patch(shadow, &keys, &HashSet::new());
        assert_eq!(shadow.in_place, HashMap::from([(1, 2), (9, 10)]));
        shadow.reference_overrides.clear();
        shadow = patch(shadow, &keys, &HashSet::new());
        assert_eq!(shadow.in_place, HashMap::from([(9, 10)]));
    }
}
