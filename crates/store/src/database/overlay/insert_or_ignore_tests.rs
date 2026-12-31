// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::TypedValue;

    use super::super::insert_or_ignore::insert_or_ignore;
    use crate::database::test_store::writer;

    fn path(value: &str) -> BTreeMap<String, TypedValue> {
        BTreeMap::from([("path".to_string(), TypedValue::Text(value.into()))])
    }

    #[test]
    fn zit_a_second_insert_of_a_key_is_ignored_and_changes_nothing() {
        let (_dir, store) = writer("insert-or-ignore");
        assert!(store.write_transaction(|rows| insert_or_ignore(rows, "path_tombstones", path("a.ts"))).unwrap());
        let changed = store.content_revision().unwrap();
        assert!(!store.write_transaction(|rows| insert_or_ignore(rows, "path_tombstones", path("a.ts"))).unwrap());
        assert_eq!(store.content_revision().unwrap(), changed);
        let rows = store.rows().query_projected("path_tombstones", &["path"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn zit_another_error_is_returned() {
        let (_dir, store) = writer("insert-or-ignore-error");
        assert!(store.write_transaction(|rows| insert_or_ignore(rows, "no_such_table", path("a.ts"))).is_err());
    }
}
