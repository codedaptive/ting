// codechi:test zit
mod integration {
    use rusqlite::OptionalExtension;

    use crate::database::test_store::{file, node, seeded, writer};
    use crate::{LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_clear_overlay_removing() {
        let mut failures = Vec::new();
        for (case, removed, trigger, expected, old, rows, pinned) in [
            ("remove", &["old", "other"][..], false, "ok", None, 0, false),
            ("absent", &["absent"][..], false, "ok", Some("overlay"), 0, false),
            ("clear fails", &["old"][..], true, "batch", Some("overlay"), 1, true),
            ("reserved", &["old", "revision"][..], false, "reserved", Some("overlay"), 1, true),
        ] {
            if std::panic::catch_unwind(|| {
                let (dir, base) = writer("clear-removing");
                base.set_metadata("old", "base", 1).unwrap();
                let base_path = base.path().to_path_buf();
                let path = dir.join("overlay.db");
                let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
                layer.overlay.set_metadata("old", "overlay", 1).unwrap();
                layer.overlay.set_metadata("other", "local", 1).unwrap();
                layer.overlay.set_metadata("keep", "retained", 1).unwrap();
                let nodes = [node("n1", "one", "one.ts", 1)];
                let files = [file("one.ts", "h1")];
                layer.write_batch_with_metadata(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }, &[], 2).unwrap();
                let raw = rusqlite::Connection::open(&path).unwrap();
                raw.execute("INSERT INTO path_tombstones VALUES ('deleted.ts')", []).unwrap();
                if trigger {
                    raw.execute_batch("CREATE TRIGGER fail_delete BEFORE DELETE ON nodes BEGIN SELECT RAISE(ABORT, 'x'); END;").unwrap();
                }
                let result = layer.clear_overlay_removing(removed);
                match expected {
                    "ok" => assert!(result.is_ok(), "{case}: {result:?}"),
                    "reserved" => assert!(matches!(result, Err(StoreError::ReservedMetadataKey { key }) if key == "revision"), "{case}"),
                    _ => assert!(result.is_err(), "{case}"),
                }
                let read = |key| -> Option<String> {
                    raw.query_row("SELECT value FROM project_metadata WHERE key = ?1", [key], |row| row.get(0)).optional().unwrap()
                };
                assert_eq!(read("old").as_deref(), old, "{case}");
                assert_eq!(read("other").as_deref(), if case == "remove" { None } else { Some("local") }, "{case}");
                assert_eq!(read("keep").as_deref(), Some("retained"), "{case}");
                assert_eq!(read("layer_kind").as_deref(), Some("overlay"), "{case}");
                assert_eq!(read("base_content_revision").is_some(), pinned, "{case}");
                let count: i64 = raw.query_row("SELECT count(*) FROM nodes", [], |row| row.get(0)).unwrap();
                assert_eq!(count, rows, "{case}");
                let tombstones: i64 = raw.query_row("SELECT count(*) FROM path_tombstones", [], |row| row.get(0)).unwrap();
                assert_eq!(tombstones, rows, "{case}");
                let base = Store::open_reader(&base_path).unwrap();
                assert_eq!(base.metadata("old").unwrap().as_deref(), Some("base"), "{case}");
                assert!(base.nodes_by_file("one.ts").unwrap().is_empty(), "{case}");
            }).is_err() { failures.push(case); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_segment_vocab_overlay_clear_removes_vocabulary() {
        let (dir, base) = crate::database::test_store::writer("segment-overlay-clear");
        let path = dir.join("overlay.db");
        let layer = crate::LayeredStore::create(&path, Box::new(base)).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("INSERT INTO name_segment_vocab VALUES ('alpha', 'alpha')", []).unwrap();
        layer.clear_overlay_removing(&[]).unwrap();
        let count: i64 = raw.query_row("SELECT count(*) FROM name_segment_vocab", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn zit_clear_removes_overlay_rows_and_the_pin() {
        let (dir, base) = seeded("overlay-clear");
        base.fill_search_counts().unwrap();
        let base_path = base.path().to_path_buf();
        let path = dir.join("overlay.db");
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        raw.execute("ATTACH DATABASE ?1 AS fixture", [base_path.to_str().unwrap()]).unwrap();
        for table in ["files", "nodes", "edges", "unresolved_refs", "search_lengths", "search_terms"] {
            raw.execute_batch(&format!("INSERT INTO {table} SELECT * FROM fixture.{table}" )).unwrap();
        }
        raw.execute_batch("INSERT INTO synthesis_inputs VALUES ('a.ts');
        INSERT INTO path_tombstones VALUES ('deleted.ts');
        INSERT INTO edge_overrides (source,target,kind) VALUES ('a1','b1','calls');
        INSERT INTO reference_overrides VALUES ('a1','name','calls',1,2);
        INSERT INTO layer_held_paths (path, blob_id) VALUES ('a.ts', 'blob');
        INSERT INTO layer_node_pairs (layer_node_id, base_node_id) VALUES ('a1', 'old-a1');
        INSERT INTO layers_below (depth, identity, \"commit\", scope_digest) VALUES (1, 'id', 'commit', 'scope');
        INSERT INTO edge_override_causes (source, target, kind, line, col, cause) VALUES ('a1', 'b1', 'calls', 1, 2, 'name');
        INSERT INTO reference_override_causes (from_node_id, reference_name, reference_kind, line, col, cause) VALUES ('a1', 'name', 'calls', 1, 2, 'name');
        INSERT INTO layer_search_totals (side, documents, tokens) VALUES ('own', 1, 2);").unwrap();
        let tables = ["files", "nodes", "edges", "unresolved_refs", "search_lengths", "search_terms",
            "synthesis_inputs", "path_tombstones", "edge_overrides", "reference_overrides",
            "layer_held_paths", "layer_node_pairs", "layers_below", "edge_override_causes",
            "reference_override_causes", "layer_search_totals"];
        for table in tables {
            let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
            assert!(count > 0, "fixture {table}");
        }
        assert!(layer.overlay.metadata("base_content_epoch").unwrap().is_some());
        layer.clear_overlay_removing(&[]).unwrap();
        assert_eq!(layer.base_pin().unwrap(), None);
        assert_eq!(layer.overlay.metadata("base_content_epoch").unwrap(), None);
        for table in tables {
            let count: i64 = raw.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
            assert_eq!(count, 0, "{table}");
        }
    }
}
