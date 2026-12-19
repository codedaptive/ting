mod integration {
    use std::collections::{HashMap, HashSet};

    use super::super::appended_copies::appended_copies;
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::reference;
    use crate::ReferenceKey;

    #[test]
    fn zit_appended_copies_only_pairs_rows_after_the_watermark_using_cached_groups() {
        let f = fixture("appended-copies");
        let key = ReferenceKey::from(&reference("b1", "replace", "b.ts"));
        for (after, expected) in [(0, HashMap::from([(1, 42)])), (1, HashMap::new())] {
            let mut shadow = f.layer.unpinned_shadow().unwrap();
            shadow.reference_overrides.clear();
            shadow.in_place.clear();
            shadow.base_groups.insert(key.clone(), vec![Some(42)]);
            let edges = shadow.edge_overrides.clone();
            let patched = appended_copies(
                &f.layer.overlay,
                &*f.layer.base,
                shadow,
                after,
                HashSet::from([key.clone()]),
            ).unwrap();
            assert_eq!(patched.in_place, expected, "after {after}");
            assert_eq!(patched.edge_overrides, edges);
            assert_eq!(patched.base_groups[&key], [Some(42)]);
            assert!(patched.reference_overrides.contains(&key));
        }
    }
}
