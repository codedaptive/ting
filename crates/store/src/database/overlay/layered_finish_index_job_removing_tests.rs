// codechi:test zit
mod integration {
    use crate::database::test_store::{file, node, writer};
    use crate::{BatchReport, IndexCompletion, LayeredStore, Store, StoreBatch, StoreError, SyncReads};

    #[test]
    fn zit_layered_finish_index_job_removing() {
        let mut failures = Vec::new();
        for via_handle in [false, true] {
            for (case, removed, metadata, bad, expected, count, own_both, own_only, merged_both) in [
                ("remove", &["both", "only"][..], &[("new", "written")][..], false, "ok", 1, None, None, "base"),
                ("absent", &["absent"][..], &[("new", "written")][..], false, "ok", 1, Some("overlay"), Some("local"), "overlay"),
                ("batch fails", &["both", "only"][..], &[("new", "written")][..], true, "batch", 0, Some("overlay"), Some("local"), "overlay"),
                ("reserved", &["both", "revision"][..], &[("new", "written")][..], false, "reserved", 0, Some("overlay"), Some("local"), "overlay"),
                ("overlap", &["both"][..], &[("both", "changed")][..], false, "overlap", 0, Some("overlay"), Some("local"), "overlay"),
            ] {
                if std::panic::catch_unwind(|| {
                    let (dir, base) = writer("layered-finish-removing");
                    base.set_metadata("both", "base", 1).unwrap();
                    let base_path = base.path().to_path_buf();
                    let path = dir.join("overlay.db");
                    let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
                    layer.overlay.set_metadata("both", "overlay", 1).unwrap();
                    layer.overlay.set_metadata("only", "local", 1).unwrap();
                    layer.begin_index_job(2).unwrap();
                    let raw = rusqlite::Connection::open(&path).unwrap();
                    raw.execute_batch("CREATE TRIGGER fail_node BEFORE INSERT ON nodes WHEN NEW.id='bad' BEGIN SELECT RAISE(ABORT, 'node'); END;").unwrap();
                    let nodes = [if bad { node("bad", "bad", "one.ts", 1) } else { node("n1", "one", "one.ts", 1) }];
                    let files = [file("one.ts", "h1")];
                    let batch = StoreBatch { nodes: &nodes, files: &files, ..Default::default() };
                    let result = if via_handle {
                        layer.into_store().finish_index_job_removing(&batch, metadata, removed, 3)
                    } else {
                        layer.finish_index_job_removing(&batch, metadata, removed, 3)
                    };
                    match expected {
                        "ok" => assert_eq!(result.unwrap(), (BatchReport { nodes: 1, files: 1, ..Default::default() }, 1), "{case}, handle={via_handle}"),
                        "reserved" => assert!(matches!(result, Err(StoreError::ReservedMetadataKey { key }) if key == "revision"), "{case}, handle={via_handle}"),
                        "overlap" => assert!(matches!(result, Err(StoreError::MetadataSetAndRemoved { key }) if key == "both"), "{case}, handle={via_handle}"),
                        _ => assert!(result.is_err(), "{case}, handle={via_handle}"),
                    }
                    let base = Store::open_reader(&base_path).unwrap();
                    assert_eq!(base.metadata("both").unwrap().as_deref(), Some("base"), "{case}");
                    assert_eq!(base.metadata("new").unwrap(), None, "{case}");
                    assert_eq!(base.write_count().unwrap(), 0, "{case}");
                    assert!(base.nodes_by_file("one.ts").unwrap().is_empty(), "{case}");
                    let reader = LayeredStore::open_reader(&path, Box::new(base)).unwrap();
                    assert_eq!(reader.own_metadata("both").unwrap().as_deref(), own_both, "{case}");
                    assert_eq!(reader.own_metadata("only").unwrap().as_deref(), own_only, "{case}");
                    assert_eq!(reader.metadata("both").unwrap().as_deref(), Some(merged_both), "{case}");
                    assert_eq!(reader.metadata("only").unwrap().as_deref(), own_only, "{case}");
                    assert_eq!(reader.own_metadata("new").unwrap().as_deref(), if count == 1 { Some("written") } else { None }, "{case}");
                    let node_count: i64 = raw.query_row("SELECT count(*) FROM nodes", [], |row| row.get(0)).unwrap();
                    assert_eq!(node_count, if count == 1 { 1 } else { 0 }, "{case}");
                    assert_eq!(reader.write_count().unwrap(), count, "{case}");
                    assert_eq!(reader.completion().unwrap(), if count == 1 { IndexCompletion::Unrecorded } else { IndexCompletion::Incomplete }, "{case}");
                }).is_err() { failures.push((case, via_handle)); }
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
