// codechi:test zit
mod integration {
    use std::collections::HashMap;

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{node, reference, writer};
    use crate::{LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, StoreBatch};

    #[test]
    fn zit_only_mapped_pending_copies_answer_at_base_ids() {
        let f = fixture("pending-copy-filter");
        for (pairs, expected) in [
            (HashMap::new(), vec![]),
            (HashMap::from([(2, 42)]), vec![]),
            (HashMap::from([(1, 17), (2, 42)]), vec![Some(17)]),
        ] {
            let shadow = f.layer.unpinned_shadow().unwrap().with_in_place(pairs);
            let rows = f.layer.pending_in_place(&shadow, None).unwrap();
            assert_eq!(rows.iter().map(|r| r.row_id).collect::<Vec<_>>(), expected, "{:?}", shadow.in_place);
        }
    }

    #[test]
    fn zit_a_requeued_base_row_answers_pending_at_its_base_id_and_a_parked_one_not_at_all() {
        let (dir, base) = writer("pending-in-place");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        let call = reference("a", "util.get", "a.ts");
        let mut import = reference("a", "lib", "a.ts");
        import.reference_kind = shared::ReferenceKind::Edge(EdgeKind::Imports);
        let parked = reference("a", "util.put", "a.ts");
        let refs = [call.clone(), import.clone(), parked.clone()];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &refs, ..Default::default() }).unwrap();
        let keys: Vec<ReferenceKey> = refs.iter().map(ReferenceKey::from).collect();
        base.park_references_by_key(&keys).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        // The two parked base rows named `get` and `lib` come back pending in the overlay; `put` stays parked.
        assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&["get", "lib"])).unwrap(), 2);
        let shadow = layer.shadowed_reads().unwrap();
        let mut every = layer.pending_in_place(&shadow, None).unwrap();
        every.sort_by_key(|r| r.row_id);
        assert_eq!(every.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(), [(Some(1), "util.get"), (Some(2), "lib")]);
        let prerequisites = layer.pending_in_place(&shadow, Some(true)).unwrap();
        assert_eq!(prerequisites.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["lib"]);
        let merged = layer.pending_references_after(0, 10, None).unwrap();
        assert_eq!(merged.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(), [(Some(1), "util.get"), (Some(2), "lib")]);
    }
}
