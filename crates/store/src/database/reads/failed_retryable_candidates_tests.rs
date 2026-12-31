// codechi:test rit
mod integration {
    use persistence_kit::TypedValue::{Int, Text};
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{reference, writer};
    use crate::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn four_lookups_return_each_failed_id_once_with_the_names_that_matched_it() {
        let (_dir, store) = writer("candidate-lookups");
        let refs = ["other.get", "util.get", "util.pending"].map(|name| reference("s", name, "s.ts"));
        store.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        store.park_references(&store.pending_references_after(0, 2, None).unwrap(), &HideCauses::new()).unwrap();
        store.rows().update("unresolved_refs", [
            ("module_parked".into(), Int(1)), ("name_tail".into(), Text("module:m".into())),
        ].into(), &text_eq("unresolved_refs", "reference_name", "util.get")).unwrap();
        for (names, expected) in [
            (vec![], vec![]),
            (vec!["module:m"], vec![(2, vec!["module:m"])]),
            (vec!["util.get"], vec![(2, vec!["util.get"])]),
            (vec!["get"], vec![(1, vec!["get"]), (2, vec!["get"])]),
            (vec!["util"], vec![(2, vec!["util"])]),
            (vec!["other"], vec![]),
            (
                vec!["util", "get", "util.get", "module:m", "get"],
                vec![(1, vec!["get"]), (2, vec!["get", "module:m", "util", "util.get"])],
            ),
        ] {
            let rows = store.failed_retryable_candidates(&names).unwrap();
            let mut found: Vec<(i64, Vec<&str>)> =
                rows.iter().map(|r| (r.row_id, r.matched.iter().map(String::as_str).collect())).collect();
            found.sort_unstable();
            assert_eq!(found, expected, "{names:?}");
        }
    }
}
