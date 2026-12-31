// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{BatchReport, IndexCompletion, StoreBatch, StoreError};

    #[test]
    fn zit_finish_index_job_removing() {
        let mut failures = Vec::new();
        for (case, removed, metadata, bad, expected, count, value) in [
            ("remove", &["old"][..], &[("new", "written")][..], false, "ok", 1, None),
            ("absent", &["absent"][..], &[("new", "written")][..], false, "ok", 1, Some("original")),
            ("batch fails", &["old"][..], &[("new", "written")][..], true, "batch", 0, Some("original")),
            ("reserved", &["old", "revision"][..], &[("new", "written")][..], false, "reserved", 0, Some("original")),
            ("overlap", &["old"][..], &[("old", "changed")][..], false, "overlap", 0, Some("original")),
        ] {
            if std::panic::catch_unwind(|| {
                let (_dir, store) = writer("finish-removing");
                store.set_metadata("old", "original", 1).unwrap();
                store.begin_index_job(2).unwrap();
                store.mark_copied_in(2).unwrap();
                let raw = rusqlite::Connection::open(store.path()).unwrap();
                raw.execute_batch("CREATE TRIGGER fail_node BEFORE INSERT ON nodes WHEN NEW.id='bad' BEGIN SELECT RAISE(ABORT, 'node'); END;").unwrap();
                let nodes = [if bad { node("bad", "bad", "one.ts", 1) } else { node("n1", "one", "one.ts", 1) }];
                let files = [file("one.ts", "h1")];
                let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
                let result = store.finish_index_job_removing(&batch, metadata, removed, 3);
                match expected {
                    "ok" => assert_eq!(result.unwrap(), (BatchReport { nodes: 1, files: 1, ..Default::default() }, 1), "{case}"),
                    "reserved" => assert!(matches!(result, Err(StoreError::ReservedMetadataKey { key }) if key == "revision"), "{case}"),
                    "overlap" => assert!(matches!(result, Err(StoreError::MetadataSetAndRemoved { key }) if key == "old"), "{case}"),
                    _ => assert!(result.is_err(), "{case}"),
                }
                assert_eq!(store.write_count().unwrap(), count, "{case}");
                assert_eq!(store.copied_in().unwrap(), count == 0, "{case}");
                assert_eq!(store.completion().unwrap(), if count == 1 { IndexCompletion::Complete } else { IndexCompletion::Incomplete }, "{case}");
                assert_eq!(store.metadata("old").unwrap().as_deref(), value, "{case}");
                assert_eq!(store.metadata("new").unwrap().as_deref(), if count == 1 { Some("written") } else { None }, "{case}");
                assert_eq!(store.nodes_by_file("one.ts").unwrap().len(), if count == 1 { 1 } else { 0 }, "{case}");
            }).is_err() { failures.push(case); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
