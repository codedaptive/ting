// codechi:test zit
//! `LayeredStore::completion` folds the stack's states, refused on a stale pin.

mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{IndexCompletion, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_completion() {
        // (case, base state, incomplete middle, stale pin, expected)
        let rows = [
            ("incomplete-base", IndexCompletion::Incomplete, false, false, Some(IndexCompletion::Incomplete)),
            ("unrecorded-base", IndexCompletion::Unrecorded, false, false, Some(IndexCompletion::Unrecorded)),
            ("complete-base", IndexCompletion::Complete, false, false, Some(IndexCompletion::Complete)),
            ("incomplete-middle", IndexCompletion::Complete, true, false, Some(IndexCompletion::Incomplete)),
            ("stale-pin", IndexCompletion::Complete, false, true, None),
        ];
        let mut failed = Vec::new();
        for (case, base_state, middle, stale, expected) in rows {
            if std::panic::catch_unwind(|| {
                let (dir, base) = writer(case);
                match base_state {
                    IndexCompletion::Incomplete => base.begin_index_job(1).unwrap(),
                    IndexCompletion::Complete => base.set_metadata("write_count", "1", 1).unwrap(),
                    IndexCompletion::Unrecorded => {}
                }
                let base_path = base.path().to_path_buf();
                let layer = if middle {
                    let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
                    middle.begin_index_job(1).unwrap();
                    LayeredStore::create(&dir.join("overlay.db"), Box::new(middle)).unwrap()
                } else {
                    LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap()
                };
                layer.overlay.set_metadata("write_count", "2", 1).unwrap();
                if stale {
                    let base_writer = Store::open_writer(&base_path).unwrap();
                    base_writer.write_batch(&StoreBatch { files: &[file("moved.ts", "v1")], ..Default::default() }).unwrap();
                }
                match expected {
                    Some(expected) => assert_eq!(layer.completion().unwrap(), expected, "{case}"),
                    None => assert!(matches!(layer.completion(), Err(StoreError::StaleLayer { .. })), "{case}"),
                }
            }).is_err() {
                failed.push(case);
            }
        }
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    }
}
