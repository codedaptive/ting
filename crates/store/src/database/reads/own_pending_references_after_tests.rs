// codechi:test zit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use crate::database::test_store::{reference, writer};
    use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch};

    #[test]
    fn zit_own_pending_references_page_only_the_write_layer() {
        let (dir, base) = writer("store-own-pending");
        let refs = [reference("a", "base", "a.ts"), reference("a", "copied", "a.ts")];
        base.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        assert_eq!(base.own_pending_references_after(0, 10, None).unwrap(), base.pending_references_after(0, 10, None).unwrap());
        base.park_references_by_key(&[ReferenceKey::from(&refs[1])], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert!(layer.into_store().own_pending_references_after(0, 10, None).unwrap().is_empty());

        let (dir, base) = writer("store-own-pending-copied");
        base.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&refs[1])], &HideCauses::new()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(ReferenceWrites::requeue_parked_references(&layer, Some(&["copied"])).unwrap(), 1);
        let handle = layer.into_store();
        let mut own = [reference("b", "first", "b.ts"), reference("b", "second", "b.ts")];
        own[1].reference_kind = ReferenceKind::Edge(EdgeKind::Imports);
        handle.write_batch(&StoreBatch { references: &own, ..Default::default() }).unwrap();
        let first = handle.own_pending_references_after(0, 2, None).unwrap();
        assert_eq!(first.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(),
            [(Some(2), "copied"), (Some(1099511627778), "first")]);
        let rest = handle.own_pending_references_after(first[1].row_id.unwrap(), 10, None).unwrap();
        assert_eq!(rest.iter().map(|r| (r.row_id, r.reference_name.as_str())).collect::<Vec<_>>(),
            [(Some(1099511627779), "second")]);
        for (filter, expected) in [(true, vec!["second"]), (false, vec!["copied", "first"])] {
            let rows = handle.own_pending_references_after(0, 10, Some(filter)).unwrap();
            assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), expected);
        }
    }
}
