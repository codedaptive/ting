// codechi:test rit
mod integration {
    use std::collections::HashMap;

    use shared::{EdgeKind, ReferenceKind};

    use crate::database::test_store::{node, reference, writer};
    use crate::{LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch};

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
        assert_eq!(ReferenceWrites::park_references_by_key(&layer, &[ReferenceKey::from(&twin)]).unwrap(), 2);
        assert_eq!(ReferenceWrites::delete_references_by_key(&layer, &[ReferenceKey::from(&other)]).unwrap(), 1);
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
    fn zit_a_plain_hidden_key_answers_nothing_in_place() {
        let (dir, base) = writer("in-place-none");
        let value = reference("a", "util.get", "a.ts");
        let nodes = [node("a", "alpha", "a.ts", 1)];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &[value.clone()], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        ReferenceWrites::delete_references_by_key(&layer, &[ReferenceKey::from(&value)]).unwrap();
        assert!(layer.shadowed_reads().unwrap().in_place.is_empty());
    }
}
