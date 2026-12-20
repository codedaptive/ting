// codechi:test rit
mod integration {
    use std::collections::BTreeMap;

    use ::shared::EdgeKind;
    use persistence_kit::{RowStore, StoragePredicate, TypedValue};

    use crate::database::base::change_counting_rows::ChangeCountingRows;
    use crate::database::search_counts::clear_search_counts_pending::clear_search_counts_pending;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::database::writes::node_values::node_values;
    use crate::database::writes::reference_values::reference_values;
    use crate::row::{edge_to_columns, file_record_to_columns, storage_values};

    fn node_row() -> BTreeMap<String, TypedValue> {
        node_values(&node("n", "name", "a.ts", 1)).unwrap()
    }

    fn edge_row() -> BTreeMap<String, TypedValue> {
        storage_values(edge_to_columns(&edge("a", "b", EdgeKind::Calls, Some(1))).unwrap())
    }

    fn reference_row() -> BTreeMap<String, TypedValue> {
        reference_values(&reference("a", "b", "a.ts")).unwrap()
    }

    fn file_row(record: &::shared::FileRecord) -> BTreeMap<String, TypedValue> {
        storage_values(file_record_to_columns(record).unwrap())
    }

    #[test]
    fn zit_change_counting_rows_insert_counts_each_index_row_type() {
        let (_dir, store) = writer("count-insert");
        let inner = store.rows();
        for (table, values) in [("nodes", node_row()), ("edges", edge_row()), ("unresolved_refs", reference_row())] {
            let rows = ChangeCountingRows::new(inner.as_ref(), None);
            assert!(!rows.changed());
            rows.insert(table, values).unwrap();
            assert!(rows.changed(), "{table}");
        }
    }

    #[test]
    fn zit_change_counting_rows_upsert_counts_each_index_row_type() {
        let (_dir, store) = writer("count-upsert");
        let inner = store.rows();
        for (table, values, key) in [
            ("nodes", node_row(), "id"),
            ("edges", edge_row(), "id"),
            ("unresolved_refs", reference_row(), "id"),
        ] {
            let rows = ChangeCountingRows::new(inner.as_ref(), None);
            rows.upsert(table, values, &[key.into()]).unwrap();
            assert!(rows.changed(), "{table}");
        }
    }

    #[test]
    fn zit_change_counting_rows_update_counts_only_affected_rows() {
        let (_dir, store) = writer("count-update");
        let inner = store.rows();
        let values = BTreeMap::from([("name".into(), TypedValue::Text("new".into()))]);
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.update("nodes", values.clone(), &StoragePredicate::IsTrue).unwrap(), 0);
        assert!(!rows.changed());
        inner.insert("nodes", node_row()).unwrap();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.update("nodes", values, &StoragePredicate::IsTrue).unwrap(), 1);
        assert!(rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_delete_counts_only_affected_rows() {
        let (_dir, store) = writer("count-delete");
        let inner = store.rows();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.delete("nodes", &StoragePredicate::IsTrue).unwrap(), 0);
        assert!(!rows.changed());
        inner.insert("nodes", node_row()).unwrap();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.delete("nodes", &StoragePredicate::IsTrue).unwrap(), 1);
        assert!(rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_file_delete_counts() {
        let (_dir, store) = writer("count-file-delete");
        let inner = store.rows();
        inner.upsert("files", file_row(&file("a.ts", "hash")), &["path".into()]).unwrap();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.delete("files", &StoragePredicate::IsTrue).unwrap(), 1);
        assert!(rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_new_file_counts() {
        let (_dir, store) = writer("count-file-new");
        let inner = store.rows();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        rows.upsert("files", file_row(&file("a.ts", "hash")), &["path".into()]).unwrap();
        assert!(rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_file_stat_refresh_does_not_count() {
        let (_dir, store) = writer("count-file-stat");
        let inner = store.rows();
        let mut record = file("a.ts", "hash");
        record.generated = Some(true);
        inner.upsert("files", file_row(&record), &["path".into()]).unwrap();
        record.size = 99;
        record.modified_at = 42;
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        rows.upsert("files", file_row(&record), &["path".into()]).unwrap();
        assert!(!rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_metadata_writes_do_not_count() {
        let (_dir, store) = writer("count-metadata");
        let inner = store.rows();
        clear_search_counts_pending(inner.as_ref()).unwrap();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        let values = BTreeMap::from([
            ("key".into(), TypedValue::Text("test".into())),
            ("value".into(), TypedValue::Text("value".into())),
            ("updated_at".into(), TypedValue::Int(1)),
        ]);
        rows.insert("project_metadata", values.clone()).unwrap();
        rows.upsert("project_metadata", values, &["key".into()]).unwrap();
        assert_eq!(rows.update("project_metadata", BTreeMap::from([("value".into(), TypedValue::Text("new".into()))]), &StoragePredicate::IsTrue).unwrap(), 1);
        assert_eq!(rows.delete("project_metadata", &StoragePredicate::IsTrue).unwrap(), 1);
        assert!(!rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_sync_writes_count_like_plain_writes() {
        let (_dir, store) = writer("count-sync");
        let inner = store.rows();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        rows.insert_sync("nodes", node_row()).unwrap();
        assert!(rows.changed());
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        rows.upsert_sync("nodes", node_row(), &["id".into()]).unwrap();
        assert!(rows.changed());
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.delete_sync("nodes", &StoragePredicate::IsTrue).unwrap(), 1);
        assert!(rows.changed());
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.delete_sync("nodes", &StoragePredicate::IsTrue).unwrap(), 0);
        assert!(!rows.changed());
        let mut record = file("a.ts", "hash");
        inner.upsert("files", file_row(&record), &["path".into()]).unwrap();
        record.size = 99;
        record.modified_at = 42;
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        rows.upsert_sync("files", file_row(&record), &["path".into()]).unwrap();
        assert!(!rows.changed());
    }

    #[test]
    fn zit_change_counting_rows_reads_return_stored_values_without_counting() {
        let (_dir, store) = writer("count-reads");
        let inner = store.rows();
        inner.insert("nodes", node_row()).unwrap();
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        assert_eq!(rows.count("nodes", None).unwrap(), 1);
        let full = rows.query("nodes", None, &[], None, None).unwrap();
        assert_eq!(full.len(), 1);
        assert_eq!(full[0].get("id"), Some(&TypedValue::Text("n".into())));
        assert_eq!(full[0].get("name"), Some(&TypedValue::Text("name".into())));
        let projected = rows.query_projected("nodes", &["name"], None, &[], None, None).unwrap();
        assert_eq!(projected.len(), 1);
        assert_eq!(projected[0].get("name"), Some(&TypedValue::Text("name".into())));
        assert_eq!(projected[0].get("id"), None);
        assert!(!rows.changed());
    }
}
