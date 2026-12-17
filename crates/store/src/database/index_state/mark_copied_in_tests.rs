// codechi:test zit
//! `mark_copied_in` writes only the target's stamped mark without moving revisions.

mod integration {
    use crate::database::test_store::writer;
    use crate::{LayeredStore, Store, StoreError};
    use rusqlite::OptionalExtension;

    #[test]
    fn zit_mark_copied_in() {
        for case in ["writer", "reader", "overlay"] {
            let (dir, base) = writer(case);
            let base_path = base.path().to_path_buf();
            let store = if case == "overlay" {
                LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
            } else { base };
            let reader = (case == "reader").then(|| Store::open_reader(store.path()).unwrap());
            let revision = store.revision().unwrap();
            let content = store.content_revision().unwrap();
            let result = reader.as_ref().unwrap_or(&store).mark_copied_in(123);
            if case == "reader" { assert!(matches!(result, Err(StoreError::ReadOnly)), "{case}"); }
            else { result.unwrap(); }
            let raw = rusqlite::Connection::open(store.path()).unwrap();
            let row: Option<(String, i64)> = raw.query_row(
                "SELECT value, updated_at FROM project_metadata WHERE key='copied_in'", [], |r| Ok((r.get(0)?, r.get(1)?)),
            ).optional().unwrap();
            assert_eq!(row, (case != "reader").then(|| ("123".into(), 123)), "{case}");
            assert_eq!(store.revision().unwrap(), revision, "{case}");
            assert_eq!(store.content_revision().unwrap(), content, "{case}");
            if case == "overlay" {
                assert_eq!(Store::open_reader(&base_path).unwrap().metadata("copied_in").unwrap(), None);
            }
        }
    }
}
