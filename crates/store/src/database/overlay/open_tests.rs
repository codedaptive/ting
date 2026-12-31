// codechi:test zit
mod integration {
    use std::time::Duration;

    use crate::database::test_store::{seeded, writer};
    use crate::database::{Store, StoreError};
    use crate::schema::{LAYER_KIND_INDEX, LAYER_KIND_KEY};
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_open_keeps_the_pin_and_overlay_rows() {
        let (dir, base) = writer("overlay-reopen");
        let base_path = base.path().to_path_buf();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.write_batch_pinned(&StoreBatch::default(), 73).unwrap();
        drop(layer);
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("INSERT INTO path_tombstones (path) VALUES ('deleted.ts')", []).unwrap();
        drop(raw);
        let reopened = LayeredStore::open(&path, Box::new(Store::open_reader(&base_path).unwrap())).unwrap();
        assert_eq!(reopened.base_pin().unwrap(), Some(73));
        let raw = rusqlite::Connection::open(&path).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM path_tombstones WHERE path='deleted.ts'", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn zit_open_refuses_a_plain_index() {
        let (_index_dir, index) = seeded("overlay-open-index");
        let path = index.path().to_path_buf();
        drop(index);
        let (_base_dir, base) = writer("overlay-open-index-base");
        assert!(matches!(LayeredStore::open(&path, Box::new(base)),
            Err(StoreError::NotAnOverlay { path: p }) if p == path));
    }

    #[test]
    fn zit_open_missing_overlay_returns_no_index_without_creating_it() {
        let (dir, base) = writer("overlay-open-missing");
        let path = dir.join("missing.db");
        assert!(matches!(LayeredStore::open(&path, Box::new(base)),
            Err(StoreError::NoIndex { path: p }) if p == path));
        assert!(!path.exists());
    }

    #[test]
    fn zit_ordinary_store_opens_refuse_an_overlay_without_its_base() {
        let (dir, base) = writer("overlay-refuse-ordinary-open");
        let path = dir.join("overlay.db");
        drop(LayeredStore::create(&path, Box::new(base)).unwrap());
        assert!(matches!(Store::open_reader(&path), Err(StoreError::OverlayNeedsBase { path: p }) if p == path));
        assert!(matches!(Store::open_writer(&path), Err(StoreError::OverlayNeedsBase { path: p }) if p == path));
        assert!(matches!(Store::open_writer_with_busy_timeout(&path, Duration::from_millis(10)),
            Err(StoreError::OverlayNeedsBase { path: p }) if p == path));
    }

    #[test]
    fn zit_ordinary_opens_accept_indexes_with_absent_or_explicit_index_kind() {
        for explicit in [false, true] {
            let (_dir, index) = seeded("overlay-plain-index");
            let path = index.path().to_path_buf();
            if explicit {
                index.set_metadata(LAYER_KIND_KEY, LAYER_KIND_INDEX, 1).unwrap();
            }
            drop(index);
            assert_eq!(Store::open_reader(&path).unwrap().counts().unwrap().nodes, 3);
            assert_eq!(Store::open_writer(&path).unwrap().counts().unwrap().nodes, 3);
        }
    }
}
