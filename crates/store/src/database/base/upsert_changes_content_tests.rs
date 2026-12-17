// codechi:test rit
//! `upsert_changes_content`: a `files` upsert counts unless the stored row matches outside the stat columns;
//! index tables always count; metadata never does.

mod integration {
    use ::shared::{ExtractionError, FileRecord, Severity};

    use crate::database::base::upsert_changes_content::upsert_changes_content;
    use crate::database::test_store::{file, writer};
    use crate::row::{file_record_to_columns, storage_values};

    fn stored(record: &FileRecord) -> std::collections::BTreeMap<String, persistence_kit::TypedValue> {
        storage_values(file_record_to_columns(record).expect("columns"))
    }

    fn with_errors_and_generated() -> FileRecord {
        let mut record = file("a.ts", "hash");
        record.errors = Some(vec![ExtractionError {
            message: "parse error".into(),
            file_path: Some("a.ts".into()),
            line: Some(1),
            column: Some(2),
            severity: Severity::Error,
            code: None,
        }]);
        record.generated = Some(true);
        record
    }

    #[test]
    fn zit_a_file_with_no_stored_row_is_a_change() {
        let (_dir, store) = writer("upsert-content-new");
        let rows = store.rows();
        assert!(upsert_changes_content(rows.as_ref(), "files", &stored(&file("a.ts", "hash"))).expect("read"));
    }

    #[test]
    fn zit_the_same_row_or_a_stat_refresh_is_not_a_change() {
        let (_dir, store) = writer("upsert-content-same");
        let rows = store.rows();
        let mut record = with_errors_and_generated();
        rows.upsert("files", stored(&record), &["path".into()]).expect("upsert");
        assert!(!upsert_changes_content(rows.as_ref(), "files", &stored(&record)).expect("read"));
        record.size = 1234;
        record.modified_at = 99;
        assert!(!upsert_changes_content(rows.as_ref(), "files", &stored(&record)).expect("read"));
    }

    #[test]
    fn zit_a_change_outside_the_stat_columns_is_a_change() {
        let (_dir, store) = writer("upsert-content-changed");
        let rows = store.rows();
        let record = with_errors_and_generated();
        rows.upsert("files", stored(&record), &["path".into()]).expect("upsert");
        let mut hash = record.clone();
        hash.content_hash = "other".into();
        assert!(upsert_changes_content(rows.as_ref(), "files", &stored(&hash)).expect("read"));
        let mut errors = record.clone();
        errors.errors = None;
        assert!(upsert_changes_content(rows.as_ref(), "files", &stored(&errors)).expect("read"));
        let mut generated = record;
        generated.generated = Some(false);
        assert!(upsert_changes_content(rows.as_ref(), "files", &stored(&generated)).expect("read"));
    }

    #[test]
    fn zit_values_without_a_path_are_a_change() {
        let (_dir, store) = writer("upsert-content-no-path");
        let rows = store.rows();
        let mut values = stored(&file("a.ts", "hash"));
        values.remove("path");
        assert!(upsert_changes_content(rows.as_ref(), "files", &values).expect("read"));
    }

    #[test]
    fn zit_index_tables_count_and_metadata_does_not() {
        let (_dir, store) = writer("upsert-content-tables");
        let rows = store.rows();
        let values = stored(&file("a.ts", "hash"));
        for table in ["nodes", "edges", "unresolved_refs"] {
            assert!(upsert_changes_content(rows.as_ref(), table, &values).expect("no read"), "{table}");
        }
        assert!(!upsert_changes_content(rows.as_ref(), "project_metadata", &values).expect("no read"));
    }
}
