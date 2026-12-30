// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use ::shared::Language;
    use crate::database::test_store::reference;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::database::StoreError;
    use crate::test_dir::TestDir;
    use crate::HideCauses;

    fn parked(label: &str) -> (TestDir, Store) {
        let (dir, store) = writer(label);
        let mut refs: Vec<_> = [
            "x", "a.x", "x.b", ".x", "x.", "a.x.b", "xx", "a.xx", "X", "a..b",
        ]
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut r = reference("s", name, if i < 5 { "a.ts" } else { "b.ts" });
            r.line = i as u32 + 1;
            r
        })
        .collect();
        let mut other = reference("s", "a.x", "other.rs");
        other.language = Some(Language::Rust);
        refs.push(other);
        store
            .write_batch(&StoreBatch {
                references: &refs,
                ..StoreBatch::default()
            })
            .unwrap();
        let pending = store.pending_references_after(0, 100, None).unwrap();
        store.park_references(&pending, &HideCauses::new()).unwrap();
        store
            .write_batch(&StoreBatch {
                references: &[reference("p", "a.x", "pending.ts")],
                ..StoreBatch::default()
            })
            .unwrap();
        (dir, store)
    }

    fn files(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    fn rows(store: &Store) -> Vec<std::collections::BTreeMap<String, crate::row::SqlValue>> {
        let order = crate::database::query::ascending::ascending("unresolved_refs", &["id"]);
        store
            .rows()
            .query("unresolved_refs", None, &order, None, None)
            .unwrap()
            .into_iter()
            .map(|r| crate::row::sql_row(r).unwrap())
            .collect()
    }

    #[test]
    fn zit_resurrect_reads_requeue_none_returns_count_files_and_preserves_other_rows() {
        let (_dir, store) = parked("language-all");
        let before = rows(&store);
        let revision = store.revision().unwrap();
        assert_eq!(
            store
                .requeue_parked_references_by_language(Language::Typescript, None, &BTreeSet::new())
                .unwrap(),
            (10, files(&["a.ts", "b.ts"]))
        );
        assert_eq!(store.revision().unwrap(), revision + 1);
        let mut expected = before;
        for row in &mut expected[..10] {
            row.insert(
                "status".into(),
                crate::row::SqlValue::Text("pending".into()),
            );
        }
        assert_eq!(
            rows(&store),
            expected,
            "only matching statuses may change, never tails or payload"
        );
        assert_eq!(
            store
                .requeue_parked_references_by_language(Language::Typescript, None, &BTreeSet::new())
                .unwrap(),
            (0, files(&[]))
        );
    }

    #[test]
    fn zit_resurrect_reads_requeue_segments_match_any_whole_case_sensitive_part_once() {
        let (_dir, store) = parked("language-segments");
        assert_eq!(
            store
                .requeue_parked_references_by_language(
                    Language::Typescript,
                    Some(&["x", "x", "absent"]),
                    &BTreeSet::new(),
                )
                .unwrap(),
            (6, files(&["a.ts", "b.ts"]))
        );
        let names: Vec<_> = store
            .pending_references_after(0, 100, None)
            .unwrap()
            .into_iter()
            .map(|r| r.reference_name)
            .collect();
        assert_eq!(names, ["x", "a.x", "x.b", ".x", "x.", "a.x.b", "a.x"]);
        assert_eq!(
            store
                .requeue_parked_references_by_language(Language::Typescript, Some(&[""]), &BTreeSet::new())
                .unwrap(),
            (1, files(&["b.ts"]))
        );
        assert_eq!(
            store
                .requeue_parked_references_by_language(Language::Rust, None, &BTreeSet::new())
                .unwrap(),
            (1, files(&["other.rs"]))
        );
    }

    #[test]
    fn zit_resurrect_reads_requeue_empty_segments_is_writer_transaction_but_no_match() {
        let (dir, store) = parked("language-empty");
        let before = rows(&store);
        let revision = store.revision().unwrap();
        assert_eq!(
            store
                .requeue_parked_references_by_language(Language::Typescript, Some(&[]), &BTreeSet::new())
                .unwrap(),
            (0, files(&[]))
        );
        assert_eq!(rows(&store), before);
        assert_eq!(store.revision().unwrap(), revision + 1);
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        for segments in [None, Some([].as_slice()), Some(["x"].as_slice())] {
            assert!(matches!(
                reader.requeue_parked_references_by_language(Language::Typescript, segments, &BTreeSet::new()),
                Err(StoreError::ReadOnly)
            ));
        }
    }

    #[test]
    fn zit_resurrect_reads_requeue_failure_rolls_back_status_changes() {
        let (_dir, store) = parked("language-rollback");
        let before = rows(&store);
        store.set_metadata("revision", "not-an-integer", 0).unwrap();
        assert!(store
            .requeue_parked_references_by_language(Language::Typescript, None, &BTreeSet::new())
            .is_err());
        assert_eq!(rows(&store), before);
    }
}
