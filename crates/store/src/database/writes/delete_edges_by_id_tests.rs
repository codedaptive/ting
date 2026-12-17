// codechi:test zit
//! `Store::delete_edges_by_id`: only the edges named go; unknown and repeated ids are harmless.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_deletes_only_the_named_edges() {
        let (_dir, store) = seeded("delete-edges");
        let found = store
            .resolution_edges_by_target_name(&["alpha"], 500, None)
            .expect("read");
        // Into alpha: a1 -> b1, a2 -> b1 (target b1) and a2 -> a1 (target a1).
        assert_eq!(found.len(), 3);
        let first = found[0].edge_id;
        assert_eq!(
            store
                .delete_edges_by_id(&[first, first, 999_999])
                .expect("delete"),
            1
        );
        assert_eq!(store.counts().expect("counts").edges, 3);
        let left = store
            .resolution_edges_by_target_name(&["alpha"], 500, None)
            .expect("read");
        assert!(left.iter().all(|e| e.edge_id != first));
    }

    #[test]
    fn zit_no_ids_delete_nothing() {
        let (_dir, store) = seeded("delete-edges-none");
        assert_eq!(store.delete_edges_by_id(&[]).expect("delete"), 0);
        assert_eq!(store.counts().expect("counts").edges, 4);
    }
}
