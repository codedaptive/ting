// codechi:test rit
mod integration {
    use persistence_kit::TypedValue::{Int, Text};
    use shared::UnresolvedReference;

    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{file, reference, writer};
    use crate::{FileWrites, LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch};

    fn insert(store: &Store, refs: &[UnresolvedReference]) {
        store.write_batch(&StoreBatch { references: refs, ..Default::default() }).unwrap();
    }

    fn park(store: &Store, refs: &[UnresolvedReference]) {
        insert(store, refs);
        let pending = store.pending_references_after(0, 20, None).unwrap();
        store.park_references(&pending).unwrap();
    }

    fn pending(store: &dyn ReferenceReads) -> Vec<ReferenceKey> {
        let rows = store.pending_references_after(0, 20, None).unwrap();
        let mut keys: Vec<_> = rows.iter().map(ReferenceKey::from).collect();
        keys.sort_by(|a, b| a.reference_name.cmp(&b.reference_name));
        keys
    }

    // codechi:test zit
    #[test]
    fn zit_retryable_requeue_respects_held_and_stat_only_paths() {
        for (stat_only, expected_count, expected_names) in [
            (true, 2, vec!["orphan", "visible"]),
            (false, 1, vec!["visible"]),
        ] {
            let (dir, base) = writer(if stat_only { "retry-stat-path" } else { "retry-held-path" });
            let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
            base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "same")], ..Default::default() }).unwrap();
            base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if stat_only {
                let mut refreshed = file("gone.ts", "same");
                refreshed.modified_at = 42;
                FileWrites::write_batch(&layer, &StoreBatch { files: &[refreshed], ..Default::default() }).unwrap();
            } else {
                FileWrites::delete_file_rows(&layer, "gone.ts").unwrap();
            }
            let changed = layer.requeue_retryable_parked_references(&["orphan", "visible"], 10, 10).unwrap();
            let names: Vec<_> = pending(&layer).into_iter().map(|key| key.reference_name).collect();
            assert_eq!((changed, names), (expected_count, expected_names.into_iter().map(str::to_owned).collect()), "stat_only={stat_only}");
        }
    }

    // codechi:test zit
    #[test]
    fn zit_retryable_requeue_respects_middle_held_path() {
        let (dir, base) = writer("retry-middle-held-path");
        let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
        base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "gone")], ..Default::default() }).unwrap();
        base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&middle, "gone.ts").unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        let changed = top.requeue_retryable_parked_references(&["orphan", "visible"], 10, 10).unwrap();
        let names: Vec<_> = pending(&top).into_iter().map(|key| key.reference_name).collect();
        assert_eq!((changed, names), (1, vec!["visible".to_owned()]));
    }

    #[test]
    fn merged_ceilings_skip_copies_and_keep_pending_siblings_like_one_index() {
        for sibling in [false, true] {
            let (dir, base) = writer(if sibling { "retry-sibling" } else { "retry-no-sibling" });
            let oracle = Store::open_writer(&dir.join("oracle.db")).unwrap();
            let base_rows = ["a.hot", "lazy-import:pages/Item", "a.rare"].map(|s| reference("a", s, "a.ts"));
            let own = ["b.hot", "b.local"].map(|s| reference("b", s, "b.ts"));
            park(&base, &base_rows);
            park(&oracle, &[base_rows.as_slice(), own.as_slice()].concat());
            if sibling {
                insert(&base, &base_rows[2..]);
                insert(&oracle, &base_rows[2..]);
            }
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            park(&layer.overlay, &own);
            let revision = layer.overlay.revision().unwrap();
            let names = ["hot", "module:Item", "rare", "local"];
            let changed = layer.requeue_retryable_parked_references(&names, 1, 1).unwrap();
            assert_eq!(changed, 3);
            assert_eq!(layer.overlay.revision().unwrap(), revision + 1);
            assert_eq!(changed, oracle.requeue_retryable_parked_references(&names, 1, 1).unwrap());
            let merged = pending(&layer);
            assert_eq!(merged, pending(&oracle));
            assert_eq!(merged.len(), if sibling { 4 } else { 3 });
            assert_eq!(pending(&layer.overlay), merged);
            let rows = layer.overlay.rows();
            let overrides = rows.query_projected("reference_overrides", &["reference_name"], None, &[], None, None).unwrap();
            assert_eq!(overrides.len(), 2);
            assert!(overrides.iter().all(|r| r.get("reference_name").unwrap() != &Text("a.hot".into())));
            let module = text_eq("unresolved_refs", "reference_name", "lazy-import:pages/Item");
            let copy = rows.query_projected("unresolved_refs", &["status", "name_tail", "module_parked"],
                Some(&module), &[], None, None).unwrap();
            assert_eq!(copy.len(), 1);
            assert_eq!(copy[0].get("status").unwrap(), &Text("pending".into()));
            assert_eq!(copy[0].get("name_tail").unwrap(), &Text("module:Item".into()));
            assert_eq!(copy[0].get("module_parked").unwrap(), &Int(1));
            assert_eq!(layer.overlay.failed_references_by_tail(&["hot"]).unwrap().len(), 1);
            assert_eq!(layer.layered_failed_retryable_candidates(&["hot"]).unwrap().len(), 2);
        }
    }
}
