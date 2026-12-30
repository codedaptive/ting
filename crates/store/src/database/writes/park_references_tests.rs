// codechi:test rit

mod integration {
    use ::shared::EdgeKind;
    use ::shared::ReferenceKind;
    use crate::database::test_store::reference;
    use crate::database::test_store::writer;
    use crate::database::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn zit_parks_by_row_id_and_leaves_siblings_pending() {
        let (_dir, store) = writer("park");
        let references = [
            reference("a", "util.greet", "a.ts"),
            reference("a", "util.greet", "a.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &references,
                ..StoreBatch::default()
            })
            .expect("write");
        let pending = store.pending_references_after(0, 10, None).expect("read");
        assert_eq!(pending.len(), 2);
        assert_eq!(store.park_references(&pending[..1], &HideCauses::new()).expect("park"), 1);
        let left = store.pending_references_after(0, 10, None).expect("read");
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].row_id, pending[1].row_id);
    }

    #[test]
    fn zit_writes_the_tail_and_the_module_flag() {
        let (_dir, store) = writer("park-module");
        let mut route = reference("a", "lazy-import:./pages/Team", "a.ts");
        route.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        store
            .write_batch(&StoreBatch {
                references: &[route],
                ..StoreBatch::default()
            })
            .expect("write");
        let pending = store.pending_references_after(0, 10, None).expect("read");
        store.park_references(&pending, &HideCauses::new()).expect("park");
        let row = store
            .rows()
            .query_projected(
                "unresolved_refs",
                &["status", "name_tail", "module_parked"],
                None,
                &[],
                None,
                None,
            )
            .expect("read");
        let get = |c: &str| row[0].get(c).cloned();
        use persistence_kit::TypedValue::{Int, Text};
        assert_eq!(get("status"), Some(Text("failed".into())));
        assert_eq!(get("name_tail"), Some(Text("module:Team".into())));
        assert_eq!(get("module_parked"), Some(Int(1)));
    }

    #[test]
    fn zit_a_reference_without_a_row_id_is_skipped() {
        let (_dir, store) = writer("park-none");
        assert_eq!(
            store
                .park_references(&[reference("a", "x", "a.ts")], &HideCauses::new())
                .expect("park"),
            0
        );
    }
}
