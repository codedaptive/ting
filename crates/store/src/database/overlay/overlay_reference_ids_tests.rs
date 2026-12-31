// codechi:test zit
mod integration {
    use std::collections::{BTreeSet, HashMap};

    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use super::super::overlay_reference_ids::overlay_reference_ids;
    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::HideCauses;

    fn cause(name: &str) -> BTreeSet<OverrideCause> {
        BTreeSet::from([OverrideCause::Name(name.into())])
    }

    #[test]
    fn zit_reports_the_whole_group_when_one_sibling_is_wanted() {
        use crate::database::test_store::{node, reference, writer};
        use crate::{LayeredStore, ReferenceKey, StoreBatch};

        let (dir, base) = writer("overlay-reference-ids-siblings");
        let twin = reference("a", "dup", "a.ts");
        base.write_batch(&StoreBatch {
            nodes: &[node("a", "alpha", "a.ts", 1)],
            references: &[twin.clone(), reference("a", "other", "a.ts"), twin.clone()],
            ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let shadow = layer.write_shadow().unwrap();
        let (locals, copies) = layer.overlay
            .write_transaction(|rows| overlay_reference_ids(&layer, rows, &shadow, &[3], &HideCauses::from([(3, cause("dup"))]))).unwrap();
        assert_eq!(locals, HashMap::from([(3, 2)]));
        assert_eq!(copies.0, [(ReferenceKey::from(&twin), vec![(1, 1), (2, 3)])]);
        assert_eq!(copies.1, HashMap::from([(ReferenceKey::from(&twin), vec![Some(1), Some(3)])]));
        assert_eq!(layer.reference_overrides().unwrap(), [ReferenceOverride { hidden: ReferenceKey::from(&twin), causes: cause("dup") }]);
    }

    #[test]
    fn zit_maps_each_layered_id_to_the_overlay_row_a_write_acts_on() {
        let (_dir, layer) = fixture("overlay-reference-ids");
        let shadow = layer.write_shadow().unwrap();
        let ids = [1, 2, 3, DEPTH_ONE + 1, DEPTH_ONE + 2, 9, DEPTH_ONE + 9, 2 * DEPTH_ONE + 1, 2];
        let (locals, _) = layer.overlay.write_transaction(|rows| overlay_reference_ids(&layer, rows, &shadow, &ids, &HideCauses::from([(2, cause("put"))]))).unwrap();
        assert_eq!(locals, HashMap::from([(1, 2), (2, 3), (DEPTH_ONE + 1, 1), (DEPTH_ONE + 9, 9)]));
        assert_eq!(layer.overlay.counts().unwrap().pending_references, 2);
        assert_eq!(layer.shadowed_reads().unwrap().in_place, HashMap::from([(2, 1), (3, 2)]));
    }
}
