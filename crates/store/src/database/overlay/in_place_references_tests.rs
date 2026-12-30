// codechi:test rit
mod integration {
    use std::collections::{BTreeSet, HashMap};
    use std::hash::Hash;

    use shared::{EdgeKind, ReferenceKind};

    use crate::database::test_store::{node, reference, writer};
    use crate::layer_file::OverrideCause;
    use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch};

    fn causes<K: Eq + Hash>(key: K, name: &str) -> HideCauses<K> {
        HideCauses::from([(key, BTreeSet::from([OverrideCause::Name(name.into())]))])
    }

    #[test]
    fn zit_overlay_rows_of_an_overridden_key_pair_with_its_base_rows_in_order() {
        let (dir, base) = writer("in-place-references");
        let twin = reference("a", "util.get", "a.ts");
        let other = reference("a", "util.put", "a.ts");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        let refs = [twin.clone(), other.clone(), twin.clone()];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        // Parking the twin key copies both base rows into the overlay; deleting the other key copies nothing.
        assert_eq!(ReferenceWrites::park_references_by_key(&layer, &[ReferenceKey::from(&twin)], &causes(ReferenceKey::from(&twin), "util.get")).unwrap(), 2);
        assert_eq!(ReferenceWrites::delete_references_by_key(&layer, &[ReferenceKey::from(&other)], &causes(ReferenceKey::from(&other), "util.put")).unwrap(), 1);
        let base_ids: Vec<i64> = layer
            .base
            .references_from("a", &[ReferenceKind::Edge(EdgeKind::Calls)])
            .unwrap()
            .iter()
            .filter(|r| r.reference_name == "util.get")
            .filter_map(|r| r.row_id)
            .collect();
        let shadow = layer.shadowed_reads().unwrap();
        // The overlay's two copies are its rows 1 and 2; the base's twins are its rows 1 and 3.
        assert_eq!(base_ids, [1, 3]);
        assert_eq!(shadow.in_place, HashMap::from([(1, 1), (2, 3)]));
    }

    #[test]
    fn zit_in_place_references_fetches_groups_only_for_included_copies() {
        use persistence_kit::{Column, StoragePredicate};

        use super::super::in_place_references::in_place_references;
        use super::super::overlay_fixture_tests::fixture;

        let f = fixture("in-place-included");
        let shadow = f.layer.shadowed_reads().unwrap();
        let predicate = StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal"));
        for (name, expected) in [("replace", vec![(1, 2)]), ("other", vec![])] {
            let mut groups = HashMap::new();
            let pairs = in_place_references(
                f.layer.overlay.rows().as_ref(),
                &*f.layer.base,
                &shadow,
                &predicate,
                |key| key.reference_name == name,
                &mut groups,
            ).unwrap();
            assert_eq!(pairs, expected, "{name}");
            assert_eq!(groups.len(), expected.len(), "{name}");
        }
    }

    #[test]
    fn zit_a_plain_hidden_key_answers_nothing_in_place() {
        let (dir, base) = writer("in-place-none");
        let value = reference("a", "util.get", "a.ts");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        ReferenceWrites::delete_references_by_key(&layer, &[ReferenceKey::from(&value)], &causes(ReferenceKey::from(&value), "util.get")).unwrap();
        assert!(layer.shadowed_reads().unwrap().in_place.is_empty());
    }
}
