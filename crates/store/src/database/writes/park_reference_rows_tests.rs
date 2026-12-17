// codechi:test rit
//! `park_reference_rows`: park by tail and row id; a reference without a row id is skipped; an id with no stored
//! row is still sent and counts 0, so the count is the rows matched across grouped, chunked and per-reference
//! updates.

#[cfg(test)]
mod unit {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Mutex;

    use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
    use persistence_kit::TypedValue::{Int, Text};
    use persistence_kit::{
        Column, OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
        TypedValue,
    };

    use crate::database::query::text_in_chunks::IN_CHUNK;
    use crate::database::test_store::reference;
    use crate::database::writes::park_reference_rows::park_reference_rows;

    struct Update {
        table: String,
        values: BTreeMap<String, TypedValue>,
        predicate: StoragePredicate,
    }

    struct RecordingRows {
        calls: Mutex<Vec<Update>>,
        existing: BTreeSet<i64>,
    }

    impl RecordingRows {
        fn with_existing(ids: impl IntoIterator<Item = i64>) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                existing: ids.into_iter().collect(),
            }
        }
    }

    impl RowStore for RecordingRows {
        fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
            unreachable!()
        }

        fn upsert(
            &self,
            _: &str,
            _: BTreeMap<String, TypedValue>,
            _: &[String],
        ) -> StorageResult<RowHandle> {
            unreachable!()
        }

        fn update(
            &self,
            table: &str,
            values: BTreeMap<String, TypedValue>,
            predicate: &StoragePredicate,
        ) -> StorageResult<usize> {
            let exists = |id: &TypedValue| match id {
                Int(id) => self.existing.contains(id),
                _ => panic!("unexpected id: {id:?}"),
            };
            let count = match predicate {
                StoragePredicate::In(_, ids) => ids.iter().filter(|id| exists(id)).count(),
                StoragePredicate::Eq(_, id) => usize::from(exists(id)),
                _ => panic!("unexpected predicate: {predicate:?}"),
            };
            self.calls.lock().unwrap().push(Update {
                table: table.into(),
                values,
                predicate: predicate.clone(),
            });
            Ok(count)
        }

        fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
            unreachable!()
        }
        fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
            unreachable!()
        }
        fn query(
            &self,
            _: &str,
            _: Option<&StoragePredicate>,
            _: &[OrderClause],
            _: Option<usize>,
            _: Option<usize>,
        ) -> StorageResult<Vec<StorageRow>> {
            unreachable!()
        }
    }

    fn row(name: &str, id: Option<i64>) -> UnresolvedReference {
        let mut r = reference("source", name, "a.ts");
        r.row_id = id;
        r
    }

    fn module_row(id: i64) -> UnresolvedReference {
        let mut r = row("lazy-import:./x/Bar", Some(id));
        r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        r
    }

    fn assert_update(
        update: &Update,
        tail: &str,
        module: i64,
        expected_ids: &[TypedValue],
        grouped: bool,
    ) {
        assert_eq!(update.table, "unresolved_refs");
        assert_eq!(
            update.values,
            BTreeMap::from([
                ("status".to_string(), Text("failed".into())),
                ("name_tail".to_string(), Text(tail.into())),
                ("module_parked".to_string(), Int(module)),
            ])
        );
        match (&update.predicate, grouped) {
            (StoragePredicate::In(column, ids), true) => {
                assert_eq!(column, &Column::new("unresolved_refs", "id"));
                assert_eq!(ids, expected_ids);
            }
            (StoragePredicate::Eq(column, id), false) => {
                assert_eq!(column, &Column::new("unresolved_refs", "id"));
                assert_eq!(std::slice::from_ref(id), expected_ids);
            }
            (predicate, _) => panic!("unexpected predicate: {predicate:?}"),
        }
    }

    #[test]
    fn zut_unique_ids_park_one_update_per_tail() {
        let rows = RecordingRows::with_existing([11, 12, 13, 14, 15, 16]);
        let refs = [
            row("a.foo", Some(11)),
            module_row(12),
            row("b.foo", Some(13)),
            row("baz", Some(14)),
            module_row(15),
            row("c.foo", Some(16)),
        ];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 6);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(11), Int(13), Int(16)], true);
        assert_update(&calls[1], "module:Bar", 1, &[Int(12), Int(15)], true);
        assert_update(&calls[2], "baz", 0, &[Int(14)], true);
    }

    #[test]
    fn zut_grouped_park_counts_matched_rows_not_requested_ids() {
        let rows = RecordingRows::with_existing([11, 14, 16]);
        let refs = [
            row("a.foo", Some(11)),
            module_row(12),
            row("b.foo", Some(13)),
            row("baz", Some(14)),
            module_row(15),
            row("c.foo", Some(16)),
        ];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 3);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(11), Int(13), Int(16)], true);
        assert_update(&calls[1], "module:Bar", 1, &[Int(12), Int(15)], true);
        assert_update(&calls[2], "baz", 0, &[Int(14)], true);
    }

    #[test]
    fn zut_repeated_row_id_counts_only_matched_rows() {
        let rows = RecordingRows::with_existing([32]);
        let refs = [row("a.foo", Some(31)), row("baz", Some(32)), module_row(31)];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 1);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(31)], false);
        assert_update(&calls[1], "baz", 0, &[Int(32)], false);
        assert_update(&calls[2], "module:Bar", 1, &[Int(31)], false);
    }

    #[test]
    fn zut_chunked_group_counts_matched_rows() {
        let rows = RecordingRows::with_existing(
            (0..IN_CHUNK)
                .filter(|id| *id != 5)
                .map(|id| i64::try_from(id).unwrap()),
        );
        let refs: Vec<_> = (0..=IN_CHUNK)
            .map(|id| row("a.foo", Some(i64::try_from(id).unwrap())))
            .collect();
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 29_999);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let ids: Vec<_> = (0..IN_CHUNK)
            .map(|id| Int(i64::try_from(id).unwrap()))
            .collect();
        assert_update(&calls[0], "foo", 0, &ids, true);
        assert_update(
            &calls[1],
            "foo",
            0,
            &[Int(i64::try_from(IN_CHUNK).unwrap())],
            true,
        );
    }

    #[test]
    fn zut_reference_without_row_id_is_skipped_in_groups() {
        let rows = RecordingRows::with_existing([21, 22]);
        let refs = [
            row("ignored.foo", None),
            row("a.foo", Some(21)),
            row("ignored.baz", None),
            row("b.foo", Some(22)),
        ];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 2);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_update(&calls[0], "foo", 0, &[Int(21), Int(22)], true);
    }

    #[test]
    fn zut_repeated_row_id_keeps_per_reference_updates() {
        let rows = RecordingRows::with_existing([31, 32]);
        let refs = [row("a.foo", Some(31)), row("baz", Some(32)), module_row(31)];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 3);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(31)], false);
        assert_update(&calls[1], "baz", 0, &[Int(32)], false);
        assert_update(&calls[2], "module:Bar", 1, &[Int(31)], false);
    }

    #[test]
    fn zut_group_larger_than_in_chunk_splits() {
        let rows =
            RecordingRows::with_existing((0..=IN_CHUNK).map(|id| i64::try_from(id).unwrap()));
        let refs: Vec<_> = (0..=IN_CHUNK)
            .map(|id| row("a.foo", Some(i64::try_from(id).unwrap())))
            .collect();
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), IN_CHUNK + 1);
        let calls = rows.calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let ids: Vec<_> = (0..IN_CHUNK)
            .map(|id| Int(i64::try_from(id).unwrap()))
            .collect();
        assert_update(&calls[0], "foo", 0, &ids, true);
        assert_update(
            &calls[1],
            "foo",
            0,
            &[Int(i64::try_from(IN_CHUNK).unwrap())],
            true,
        );
    }
}

mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use persistence_kit::TypedValue::{Int, Text};

    use crate::database::test_store::{reference, writer};
    use crate::database::writes::park_reference_rows::park_reference_rows;
    use crate::database::StoreBatch;

    #[test]
    fn zit_grouped_park_counts_only_existing_rows() {
        let (_dir, store) = writer("resolve-park-missing-row");
        let refs = [
            reference("a", "a.greet", "a.ts"),
            reference("a", "b.greet", "a.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &refs,
                ..StoreBatch::default()
            })
            .unwrap();
        let mut failed = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(failed.len(), 2);
        let missing_id = failed.iter().map(|r| r.row_id.unwrap()).max().unwrap() + 1000;
        let mut missing = reference("a", "c.greet", "a.ts");
        missing.row_id = Some(missing_id);
        failed.push(missing);
        assert_eq!(
            store
                .write_transaction(|rows| park_reference_rows(rows, &failed))
                .unwrap(),
            2
        );
        let rows = store
            .rows()
            .query_projected(
                "unresolved_refs",
                &["id", "reference_name", "status", "name_tail", "module_parked"],
                None,
                &[],
                None,
                None,
            )
            .unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.get("id") != Some(&Int(missing_id))));
        for name in ["a.greet", "b.greet"] {
            let row = rows
                .iter()
                .find(|r| r.get("reference_name") == Some(&Text(name.into())))
                .unwrap();
            assert_eq!(row.get("status"), Some(&Text("failed".into())));
            assert_eq!(row.get("name_tail"), Some(&Text("greet".into())));
            assert_eq!(row.get("module_parked"), Some(&Int(0)));
        }
    }

    #[test]
    fn zit_resolve_batch_park_rows_marks_tails_and_skips_missing_row_id() {
        let (_dir, store) = writer("resolve-park-helper");
        let mut module = reference("a", "lazy-import:./pages/Team", "a.ts");
        module.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        let refs = [
            module,
            reference("a", "util.greet", "a.ts"),
            reference("a", "untouched", "a.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &refs,
                ..StoreBatch::default()
            })
            .unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        let mut failed = pending[..2].to_vec();
        failed.push(reference("a", "untouched", "a.ts"));
        assert_eq!(
            store
                .write_transaction(|rows| park_reference_rows(rows, &failed))
                .unwrap(),
            2
        );
        let remaining = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].reference_name, "untouched");
        let rows = store
            .rows()
            .query_projected(
                "unresolved_refs",
                &["reference_name", "status", "name_tail", "module_parked"],
                None,
                &[],
                None,
                None,
            )
            .unwrap();
        let module = rows
            .iter()
            .find(|r| r.get("reference_name") == Some(&Text("lazy-import:./pages/Team".into())))
            .unwrap();
        assert_eq!(module.get("status"), Some(&Text("failed".into())));
        assert_eq!(module.get("name_tail"), Some(&Text("module:Team".into())));
        assert_eq!(module.get("module_parked"), Some(&Int(1)));
        let plain = rows
            .iter()
            .find(|r| r.get("reference_name") == Some(&Text("util.greet".into())))
            .unwrap();
        assert_eq!(plain.get("status"), Some(&Text("failed".into())));
        assert_eq!(plain.get("name_tail"), Some(&Text("greet".into())));
        assert_eq!(plain.get("module_parked"), Some(&Int(0)));
    }
}
