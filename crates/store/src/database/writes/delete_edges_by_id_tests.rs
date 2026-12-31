// codechi:test zit
mod integration {
    use crate::database::test_store::seeded;
    use crate::HideCauses;

    #[test]
    fn zit_deletes_only_the_named_edges() {
        let (_dir, store) = seeded("delete-edges");
        let found = store
            .resolution_edges_by_target_name(&["alpha"], 500, None)
            .expect("read");
        assert_eq!(found.len(), 3);
        let first = found[0].edge_id;
        assert_eq!(
            store
                .delete_edges_by_id(&[first, first, 999_999], &HideCauses::new())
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
        assert_eq!(store.delete_edges_by_id(&[], &HideCauses::new()).expect("delete"), 0);
        assert_eq!(store.counts().expect("counts").edges, 4);
    }
}
