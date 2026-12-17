// codechi:test zit
//! `Store::completion`: Unrecorded, Incomplete and Complete from the store's own mark and count.

mod integration {
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, StoreBatch};

    #[test]
    fn zit_completion() {
        // (case, stored count, mark set, expected)
        let rows = [
            ("neither", None, false, IndexCompletion::Unrecorded),
            ("mark-only", None, true, IndexCompletion::Incomplete),
            ("count-only", Some("3"), false, IndexCompletion::Complete),
            ("count-and-mark", Some("3"), true, IndexCompletion::Incomplete),
        ];
        for (case, stored, marked, expected) in rows {
            let (_dir, store) = writer(case);
            if let Some(stored) = stored {
                store.set_metadata("write_count", stored, 1).unwrap();
            }
            if marked {
                store.set_metadata("index_incomplete", "5", 5).unwrap();
            }
            assert_eq!(store.completion().unwrap(), expected, "{case}");
        }
        let (_dir, store) = writer("job-cycle");
        store.begin_index_job(1).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
        store.finish_index_job(&StoreBatch::default(), &[], 2).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    }
}
