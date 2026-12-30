// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use ::shared::{EdgeKind, Language};
    use persistence_kit::TypedValue::Text;
    use crate::database::test_references::with_references;
    use crate::database::test_store::{edge, reference, seeded};
    use crate::{EdgeKey, HideCauses, ReferenceKey, ReferenceWrites, Store};

    fn pending_lines(store: &Store) -> Vec<u32> {
        store.pending_references_after(0, 20, None).unwrap().into_iter().map(|r| r.line).collect()
    }

    #[test]
    fn zit_park_references_by_key_changes_the_status_and_tail() {
        let (_dir, store) = seeded("layer-park-reference");
        let writer: &dyn ReferenceWrites = &store;
        let key = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        assert_eq!(writer.park_references_by_key(&[key], &HideCauses::new()).unwrap(), 1);
        assert!(pending_lines(&store).is_empty());
        let rows = store.rows().query_projected("unresolved_refs", &["status", "name_tail"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("status"), Some(&Text("failed".into())));
        assert_eq!(rows[0].get("name_tail"), Some(&Text("get".into())));
    }

    #[test]
    fn zit_delete_references_by_key_removes_only_the_selected_reference() {
        let (_dir, store) = with_references("layer-delete-reference");
        let writer: &dyn ReferenceWrites = &store;
        let key = ReferenceKey::from(&reference("a1", "zeta", "a.ts"));
        assert_eq!(writer.delete_references_by_key(&[key], &HideCauses::new()).unwrap(), 1);
        assert_eq!(pending_lines(&store), [2, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn zit_requeue_parked_references_reopens_matching_tail() {
        let (_dir, store) = with_references("layer-requeue-reference");
        let writer: &dyn ReferenceWrites = &store;
        assert_eq!(writer.requeue_parked_references(Some(&["alpha"])).unwrap(), 1);
        assert_eq!(pending_lines(&store), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn zit_requeue_by_language_returns_changed_count_and_files() {
        let (_dir, store) = with_references("layer-requeue-language");
        let writer: &dyn ReferenceWrites = &store;
        assert_eq!(writer.requeue_parked_references_by_language(Language::Typescript, Some(&["alpha"]), &BTreeSet::new()).unwrap(), (1, BTreeSet::from(["a.ts".to_string()])));
        assert_eq!(pending_lines(&store), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn zit_requeue_retryable_references_reopens_eligible_rows() {
        let (_dir, store) = with_references("layer-requeue-retryable");
        let writer: &dyn ReferenceWrites = &store;
        assert_eq!(writer.requeue_retryable_parked_references(&["alpha"], 1, 1).unwrap(), 1);
        assert_eq!(pending_lines(&store), [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn zit_replace_edges_by_key_with_references_swaps_the_selected_edge() {
        let (_dir, store) = seeded("layer-edge-to-reference");
        let writer: &dyn ReferenceWrites = &store;
        let key = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        let replacement = reference("b1", "Beta", "b.ts");
        assert_eq!(writer.replace_edges_by_key_with_references(&[key], &[replacement], &HideCauses::new()).unwrap(), 1);
        assert!(store.edges_out("b1", &[]).unwrap().is_empty());
        assert_eq!(store.counts().unwrap().edges, 3);
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["store.get", "Beta"]);
    }
}
