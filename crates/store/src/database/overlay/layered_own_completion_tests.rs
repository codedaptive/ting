// codechi:test zit
mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{IndexCompletion, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_own_completion() {
        let rows = [
            ("complete-over-incomplete", true, false, false, Some(IndexCompletion::Complete)),
            ("incomplete-over-complete", false, true, false, Some(IndexCompletion::Incomplete)),
            ("stale-pin", false, false, true, None),
        ];
        let mut failed = Vec::new();
        for (case, base_incomplete, overlay_incomplete, stale, expected) in rows {
            if std::panic::catch_unwind(|| {
                let (dir, base) = writer(case);
                if base_incomplete {
                    base.begin_index_job(1).unwrap();
                } else {
                    base.set_metadata("write_count", "1", 1).unwrap();
                }
                let base_path = base.path().to_path_buf();
                let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
                layer.overlay.set_metadata("write_count", "2", 1).unwrap();
                if overlay_incomplete {
                    layer.begin_index_job(1).unwrap();
                }
                if stale {
                    let base_writer = Store::open_writer(&base_path).unwrap();
                    base_writer.write_batch(&StoreBatch { files: &[file("moved.ts", "v1")], ..Default::default() }).unwrap();
                }
                match expected {
                    Some(expected) => assert_eq!(layer.own_completion().unwrap(), expected, "{case}"),
                    None => assert!(matches!(layer.own_completion(), Err(StoreError::StaleLayer { .. })), "{case}"),
                }
                if base_incomplete {
                    assert_eq!(layer.completion().unwrap(), IndexCompletion::Incomplete, "{case}");
                }
            }).is_err() {
                failed.push(case);
            }
        }
        assert!(failed.is_empty(), "failed cases: {failed:?}");
    }
}
