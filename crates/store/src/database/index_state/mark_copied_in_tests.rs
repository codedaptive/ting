// codechi:test zit

mod integration {
    use crate::database::test_store::{seeded, writer};
    use crate::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};
    use crate::{LayeredStore, Store, StoreError};
    use rusqlite::OptionalExtension;

    #[test]
    fn zit_a_copied_in_store_takes_a_new_epoch() {
        let (dir, source) = seeded("copied-in-epoch");
        let source_path = source.path().to_path_buf();
        let copy_path = dir.join("copy.db");
        let overlay_path = dir.join("overlay.db");
        let epoch = source.metadata(CONTENT_EPOCH_KEY).unwrap();
        assert!(epoch.is_some());
        drop(source);
        std::fs::copy(&source_path, &copy_path).unwrap();

        let copy = Store::open_writer(&copy_path).unwrap();
        copy.mark_copied_in(1).unwrap();
        let copy_epoch = copy.metadata(CONTENT_EPOCH_KEY).unwrap();
        assert!(copy_epoch.is_some());
        assert_ne!(copy_epoch, epoch);

        let source = Store::open_reader(&source_path).unwrap();
        let layer = LayeredStore::create(&overlay_path, Box::new(source)).unwrap();
        assert_eq!(layer.own_metadata(BASE_CONTENT_EPOCH_KEY).unwrap(), epoch);
        assert_eq!(layer.base_pin().unwrap(), Some(copy.content_revision().unwrap()));
        drop(layer);

        let reopened = LayeredStore::open(&overlay_path, Box::new(copy)).unwrap();
        assert!(matches!(reopened.completion(), Err(StoreError::StaleLayer { .. })));
    }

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
