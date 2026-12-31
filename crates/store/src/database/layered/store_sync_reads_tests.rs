// codechi:test zit
mod integration {
    use crate::database::test_store::seeded;
    use crate::SyncReads;

    #[test]
    fn zit_sync_reads_store_trait_matches_inherent_reads() {
        let (_dir, store) = seeded("sync-reads-store");
        store.set_metadata("k", "v", 1).unwrap();
        let reads: &dyn SyncReads = &store;
        assert_eq!(reads.metadata("k").unwrap(), Some("v".to_string()));
        assert_eq!(reads.metadata("missing").unwrap(), None);
        assert_eq!(reads.distinct_node_names().unwrap(), ["Beta", "alpha"]);
        let pending = reads.pending_references_in_files_after(&["a.ts".to_string()], 0, 10, None).unwrap();
        assert_eq!(pending.iter().map(|r| r.row_id).collect::<Vec<_>>(), [Some(1)]);
        assert_eq!(reads.has_synthesized_edges_touching_file("a.ts").unwrap(), false);
        assert_eq!(reads.was_synthesis_input("a.ts").unwrap(), false);
    }
}
