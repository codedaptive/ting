// codechi:test rit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use crate::database::test_store::{node, reference, writer};
    use crate::{LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_a_wanted_key_comes_over_whole_with_each_rows_state() {
        let (dir, base) = writer("copy-parked-base-references");
        let wanted = reference("a", "util.get", "a.ts");
        let other = reference("a", "util.put", "a.ts");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &[wanted.clone(), other.clone()], ..Default::default() })
            .unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&wanted), ReferenceKey::from(&other)]).unwrap();
        // An identical duplicate written after the park stays pending.
        base.write_batch(&StoreBatch { references: &[wanted.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.copy_parked_base_references(|reference| reference.reference_name == "util.get").unwrap();
        let copied = layer.overlay.references_from("a", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(copied.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["util.get", "util.get"]);
        assert_eq!(layer.overlay.pending_references_after(0, 10, None).unwrap().len(), 1);
    }

    #[test]
    fn zit_nothing_wanted_writes_nothing() {
        let (dir, base) = writer("copy-parked-base-none");
        let parked = reference("a", "util.get", "a.ts");
        base.write_batch(&StoreBatch { references: &[parked.clone()], ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&parked)]).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let before = layer.overlay.revision().unwrap();
        layer.copy_parked_base_references(|_| false).unwrap();
        assert_eq!(layer.overlay.revision().unwrap(), before);
    }
}
