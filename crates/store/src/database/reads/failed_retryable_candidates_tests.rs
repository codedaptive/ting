// codechi:test rit
mod integration {
    use persistence_kit::TypedValue::{Int, Text};
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{reference, writer};
    use crate::StoreBatch;

    #[test]
    fn four_lookups_return_each_failed_id_once() {
        let (_dir, store) = writer("candidate-lookups");
        let refs = ["other.get", "util.get", "util.pending"].map(|name| reference("s", name, "s.ts"));
        store.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        store.park_references(&store.pending_references_after(0, 2, None).unwrap()).unwrap();
        store.rows().update("unresolved_refs", [
            ("module_parked".into(), Int(1)), ("name_tail".into(), Text("module:m".into())),
        ].into(), &text_eq("unresolved_refs", "reference_name", "util.get")).unwrap();
        for (names, expected) in [
            (vec![], vec![]), (vec!["module:m"], vec![2]), (vec!["util.get"], vec![2]),
            (vec!["get"], vec![1, 2]), (vec!["util"], vec![2]), (vec!["other"], vec![]),
            (vec!["util", "get", "util.get", "module:m", "get"], vec![1, 2]),
        ] {
            let rows = store.failed_retryable_candidates(&names).unwrap();
            let mut ids: Vec<_> = rows.iter().map(|r| r.row_id).collect();
            ids.sort_unstable();
            assert_eq!(ids, expected, "{names:?}");
        }
    }
}
