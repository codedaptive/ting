// codechi:test zit
//! `record_caught_up` atomically records metadata and clears only the target's copied-in mark.

mod integration {
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, LayeredStore, Store, StoreError};

    #[test]
    fn zit_record_caught_up() {
        for case in ["writer", "reader", "overlay"] {
            let (dir, base) = writer(case);
            if case == "overlay" {
                base.mark_copied_in(3).unwrap();
                base.set_metadata("head", "base", 3).unwrap();
            }
            let base_path = base.path().to_path_buf();
            let store = if case == "overlay" {
                LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
            } else { base };
            store.mark_copied_in(4).unwrap();
            let reader = (case == "reader").then(|| Store::open_reader(store.path()).unwrap());
            let revision = store.revision().unwrap();
            let content = store.content_revision().unwrap();
            let count = store.write_count().unwrap();
            let result = reader.as_ref().unwrap_or(&store)
                .record_caught_up(&[("head", "new"), ("other", "value")], 9);
            if case == "reader" { assert!(matches!(result, Err(StoreError::ReadOnly)), "{case}"); }
            else { result.unwrap(); }
            let raw = rusqlite::Connection::open(store.path()).unwrap();
            let rows: Vec<(String, String, i64)> = raw.prepare(
                "SELECT key, value, updated_at FROM project_metadata WHERE key IN ('head','other','copied_in') ORDER BY key",
            ).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
            let expected = if case == "reader" { vec![("copied_in".into(), "4".into(), 4)] }
                else { vec![("head".into(), "new".into(), 9), ("other".into(), "value".into(), 9)] };
            assert_eq!(rows, expected, "{case}");
            assert_eq!(store.write_count().unwrap(), count, "{case}");
            assert_eq!(store.content_revision().unwrap(), content, "{case}");
            assert_eq!(store.revision().unwrap() > revision, case != "reader", "{case}");
            assert_ne!(store.own_completion().unwrap(), IndexCompletion::Incomplete, "{case}");
            if case == "overlay" {
                let base = Store::open_reader(&base_path).unwrap();
                assert_eq!(base.metadata("copied_in").unwrap().as_deref(), Some("3"));
                assert_eq!(base.metadata("head").unwrap().as_deref(), Some("base"));
                assert_eq!(base.metadata("other").unwrap(), None);
            }
        }
    }
}
