// codechi:test zit
mod integration {
    use super::super::layered_failed_references_named_tests::{orphan_stores, without_ids};
    use crate::database::test_store::{node, writer};
    use crate::database::IndexLayer;
    use crate::{LayeredStore, ReferenceReads, StoreBatch};

    #[test]
    fn zit_failed_references_pair_base_reference_with_top_overlay_only_node() {
        let (dir, base, oracle, base_id) = orphan_stores("failed-stack-overlay-node");
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        top.overlay.write_batch(&StoreBatch { nodes: &[node("ghost", "ghost", "ghost.ts", 1)], ..Default::default() }).unwrap();
        let named_expected = ReferenceReads::failed_references_named(&oracle, &["orphan"]).unwrap();
        let full_expected = oracle.failed_references_with_full_name(&["pkg.orphan"]).unwrap();
        assert_eq!(named_expected.len(), 1);
        assert_eq!(named_expected[0].1.id, "ghost");
        assert_eq!(full_expected.len(), 1);
        assert_eq!(full_expected[0].1.id, "ghost");
        let named = ReferenceReads::failed_references_named(&top, &["orphan"]).unwrap();
        let full = top.into_store().failed_references_with_full_name(&["pkg.orphan"]).unwrap();
        assert_eq!(without_ids(named.clone()), without_ids(named_expected));
        assert_eq!(named[0].0.row_id, Some(base_id));
        assert_eq!(without_ids(full.clone()), without_ids(full_expected));
        assert_eq!(full[0].0.row_id, Some(base_id));
    }

    #[test]
    fn zit_base_accepts_both_store_and_layered_store_in_a_three_deep_stack() {
        let (dir, base) = writer("overlay-stack");
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_revision = IndexLayer::content_revision(&middle).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        assert_eq!(top.base_pin().unwrap(), Some(middle_revision));
    }
}
