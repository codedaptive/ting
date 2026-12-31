// codechi:test zit
mod integration {
    use persistence_kit::TypedValue;

    use super::super::tombstone_path::tombstone_path;
    use crate::database::test_store::writer;

    #[test]
    fn zit_writes_one_tombstone_per_path() {
        let (_dir, store) = writer("tombstone-path");
        assert!(store.write_transaction(|rows| tombstone_path(rows, "a.ts")).unwrap());
        assert!(!store.write_transaction(|rows| tombstone_path(rows, "a.ts")).unwrap());
        assert!(store.write_transaction(|rows| tombstone_path(rows, "b.ts")).unwrap());
        let rows = store.rows().query_projected("path_tombstones", &["path"], None, &[], None, None).unwrap();
        let mut paths: Vec<_> = rows.iter().filter_map(|row| row.get("path")).collect();
        paths.sort_by_key(|value| format!("{value:?}"));
        assert_eq!(paths, [&TypedValue::Text("a.ts".into()), &TypedValue::Text("b.ts".into())]);
    }
}
