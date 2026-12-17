// codechi:test zit
//! `Store::replace_edges_with_references`: the edges go and their references come back pending, together.

mod integration {
    use crate::database::test_store::reference;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_deletes_the_edges_and_stores_the_references_pending() {
        let (_dir, store) = seeded("edges-to-refs");
        let before = store.revision().expect("revision");
        let found = store
            .resolution_edges_by_target_name(&["Beta"], 500, None)
            .expect("read");
        assert_eq!(found.len(), 1);
        let ids: Vec<i64> = found.iter().map(|e| e.edge_id).collect();
        let back = [reference("b1", "Beta", "b.ts")];
        assert_eq!(
            store
                .replace_edges_with_references(&ids, &back)
                .expect("replace"),
            1
        );
        let counts = store.counts().expect("counts");
        assert_eq!((counts.edges, counts.pending_references), (3, 2));
        assert_eq!(store.revision().expect("revision"), before + 1);
    }
}
