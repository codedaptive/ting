// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, LayeredStore};

    #[test]
    fn zit_own_completion() {
        let rows = [
            ("neither", None, false, false, IndexCompletion::Unrecorded),
            ("mark-only", None, true, false, IndexCompletion::Incomplete),
            ("count-only", Some("3"), false, false, IndexCompletion::Complete),
            ("count-and-mark", Some("3"), true, false, IndexCompletion::Incomplete),
            ("overlay-handle", None, true, true, IndexCompletion::Complete),
        ];
        let mut failed = Vec::new();
        for (case, stored, marked, layered, expected) in rows {
            if std::panic::catch_unwind(|| {
                let (dir, store) = writer(case);
                if let Some(stored) = stored {
                    store.set_metadata("write_count", stored, 1).unwrap();
                }
                if marked {
                    store.set_metadata("index_incomplete", "5", 5).unwrap();
                }
                let store = if layered {
                    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(store)).unwrap();
                    layer.overlay.set_metadata("write_count", "2", 1).unwrap();
                    layer.into_store()
                } else {
                    store
                };
                assert_eq!(store.own_completion().unwrap(), expected, "{case}");
                if layered {
                    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete, "{case}");
                } else {
                    assert_eq!(store.own_completion().unwrap(), store.completion().unwrap(), "{case}");
                }
            }).is_err() {
                failed.push(case);
            }
        }
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    }
}
