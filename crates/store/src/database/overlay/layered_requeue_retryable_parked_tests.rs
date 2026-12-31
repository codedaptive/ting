// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use persistence_kit::TypedValue::{Int, Text};
    use shared::UnresolvedReference;

    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{reference, writer};
    use crate::layer_file::{LayerFileReads, OverrideCause, ReferenceOverride};
    use crate::{HideCauses, LayeredStore, ReferenceKey, ReferenceReads, ReferenceWrites, Store, StoreBatch};

    fn insert(store: &Store, refs: &[UnresolvedReference]) {
        store.write_batch(&StoreBatch { references: refs, ..Default::default() }).unwrap();
    }

    fn park(store: &Store, refs: &[UnresolvedReference]) {
        insert(store, refs);
        let pending = store.pending_references_after(0, 20, None).unwrap();
        store.park_references(&pending, &HideCauses::new()).unwrap();
    }

    fn pending(store: &dyn ReferenceReads) -> Vec<ReferenceKey> {
        let rows = store.pending_references_after(0, 20, None).unwrap();
        let mut keys: Vec<_> = rows.iter().map(ReferenceKey::from).collect();
        keys.sort_by(|a, b| a.reference_name.cmp(&b.reference_name));
        keys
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
            let mut overrides = layer.reference_overrides().unwrap();
            overrides.sort_by(|a, b| a.hidden.reference_name.cmp(&b.hidden.reference_name));
            assert_eq!(overrides, [
                ReferenceOverride { hidden: ReferenceKey::from(&base_rows[2]), causes: BTreeSet::from([OverrideCause::Name("rare".into())]) },
                ReferenceOverride { hidden: ReferenceKey::from(&base_rows[1]), causes: BTreeSet::from([OverrideCause::Name("module:Item".into())]) },
            ]);
            let rows = layer.overlay.rows();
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

    #[test]
    fn module_parked_copies_are_hidden_by_the_asked_name_that_matched_them() {
        for (label, names, expected) in [
            ("retry-whole-name", vec!["lazy-import:pages/Item.ts", "missing"], vec![("lazy-import:pages/Item.ts", vec!["lazy-import:pages/Item.ts"])]),
            ("retry-member-tail", vec!["ts", "missing"], vec![("lazy-import:pages/Item.ts", vec!["ts"])]),
            ("retry-receiver-head", vec!["util", "missing"], vec![("util.get", vec!["util"])]),
            ("retry-receiver-and-member", vec!["util", "get"], vec![("util.get", vec!["get", "util"])]),
            ("retry-no-match", vec!["missing"], vec![]),
        ] {
            let (dir, base) = writer(label);
            park(&base, &["lazy-import:pages/Item.ts", "util.get"].map(|s| reference("a", s, "a.ts")));
            base.rows().update("unresolved_refs", [
                ("module_parked".into(), Int(1)), ("name_tail".into(), Text("module:m".into())),
            ].into(), &text_eq("unresolved_refs", "reference_name", "util.get")).unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            layer.requeue_retryable_parked_references(&names, 9, 9).unwrap();
            let mut overrides = layer.reference_overrides().unwrap();
            overrides.sort_by(|a, b| a.hidden.reference_name.cmp(&b.hidden.reference_name));
            let expected: Vec<ReferenceOverride> = expected
                .into_iter()
                .map(|(name, causes)| ReferenceOverride {
                    hidden: ReferenceKey::from(&reference("a", name, "a.ts")),
                    causes: causes.into_iter().map(|cause| OverrideCause::Name(cause.into())).collect(),
                })
                .collect();
            assert_eq!(overrides, expected, "{label}");
        }
    }
}
