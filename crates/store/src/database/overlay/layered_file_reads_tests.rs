// codechi:test rit
mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use shared::{EdgeKind, ExtractionError, Language, NodeKind, Severity};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::{FileReads, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_layered_store_size_exceeded_paths() {
        let cases = [("replacement", "a2"), ("stat path", "a.ts")];
        let mut failures = Vec::new();
        for (name, clean_hash) in cases {
            let result = std::panic::catch_unwind(|| {
                let (dir, base) = writer("layered-size-exceeded-paths");
                let oversize = |path: &str| {
                    let mut row = file(path, path);
                    row.node_count = 0;
                    row.errors = Some(vec![ExtractionError {
                        message: "extraction".into(), file_path: None, line: None, column: None,
                        severity: Severity::Warning, code: Some("size_exceeded".into()),
                    }]);
                    row
                };
                base.write_batch(&StoreBatch {
                    files: &[oversize("a.ts"), oversize("b.ts"), oversize("k.ts")], ..Default::default()
                }).unwrap();
                let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
                middle.overlay.write_batch(&StoreBatch {
                    files: &[file("a.ts", clean_hash), oversize("m.ts")], ..Default::default()
                }).unwrap();
                middle.overlay.write_transaction(|rows| {
                    rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("b.ts".into()))]))
                        .map_err(StoreError::Kit)?;
                    Ok(())
                }).unwrap();
                let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
                top.overlay.write_batch(&StoreBatch {
                    files: &[oversize("t.ts"), oversize("k.ts")], ..Default::default()
                }).unwrap();
                let expected = ["k.ts", "m.ts", "t.ts"];
                assert_eq!(<LayeredStore as FileReads>::size_exceeded_paths(&top).unwrap(), expected, "{name}");
                assert_eq!(Store::size_exceeded_paths(&top.into_store()).unwrap(), expected, "{name}");
            });
            if result.is_err() { failures.push(name); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_merged_no_extractor_counts_by_extension() {
        let (_dir, top) = super::super::layered_store_failed_parse_count_at_tests::integration::extension_stack();
        let expected = BTreeMap::from([("go".into(), 1), ("rs".into(), 3)]);
        assert_eq!(<LayeredStore as FileReads>::no_extractor_counts_by_extension(&top).unwrap(), expected);
        assert_eq!(Store::no_extractor_counts_by_extension(&top.into_store()).unwrap(), expected);
    }

    #[test]
    fn zit_merged_fallback_only_counts_by_extension() {
        let (_dir, top) = super::super::layered_store_failed_parse_count_at_tests::integration::extension_stack();
        let expected = BTreeMap::from([("js".into(), 1), ("ts".into(), 3)]);
        assert_eq!(<LayeredStore as FileReads>::fallback_only_counts_by_extension(&top).unwrap(), expected);
        assert_eq!(Store::fallback_only_counts_by_extension(&top.into_store()).unwrap(), expected);
    }

    #[test]
    fn zit_merged_fallback_only_count_shadows_both_ways() {
        let (dir, base) = writer("merged-fallback-only-count");
        let fallback = |path: &str| {
            let mut row = file(path, path);
            row.errors = Some(vec![ExtractionError {
                message: "extraction".into(), file_path: None, line: None, column: None,
                severity: Severity::Warning, code: Some("fallback_only".into()),
            }]);
            row
        };
        let files = [fallback("a.ts"), fallback("k.ts"), fallback("t.ts")];
        base.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            files: &[file("a.ts", "a2"), fallback("m.ts")], ..Default::default()
        }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(<LayeredStore as FileReads>::fallback_only_count(&layer).unwrap(), 2);
        assert_eq!(Store::fallback_only_count(&layer.into_store()).unwrap(), 2);
    }

    #[test]
    fn zit_merged_no_extractor_count_shadows_both_ways() {
        let (dir, base) = writer("merged-no-extractor-count");
        let no_extractor = |path: &str| {
            let mut row = file(path, path);
            row.node_count = 0;
            row.errors = Some(vec![ExtractionError {
                message: "extraction".into(), file_path: None, line: None, column: None,
                severity: Severity::Warning, code: Some("no_extractor".into()),
            }]);
            row
        };
        let files = [no_extractor("a.ts"), no_extractor("k.ts"), no_extractor("t.ts")];
        base.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch {
            files: &[file("a.ts", "a2"), no_extractor("m.ts")], ..Default::default()
        }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(<LayeredStore as FileReads>::no_extractor_count(&layer).unwrap(), 2);
        assert_eq!(Store::no_extractor_count(&layer.into_store()).unwrap(), 2);
    }

    #[test]
    fn zit_merged_failed_parse_count_shadows_both_ways() {
        let (dir, base) = writer("merged-failed-parse-count");
        let error = ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some("parse_error".into()),
        };
        let mut e = file("e.ts", "base-e");
        e.errors = Some(vec![error.clone()]);
        let mut k = file("k.ts", "base-k");
        k.errors = Some(vec![error.clone()]);
        let mut t = file("t.ts", "base-t");
        t.errors = Some(vec![error.clone()]);
        base.write_batch(&StoreBatch { files: &[e, file("c.ts", "base-c"), k, t], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut c = file("c.ts", "overlay-c");
        c.errors = Some(vec![error]);
        layer.overlay.write_batch(&StoreBatch { files: &[file("e.ts", "overlay-e"), c], ..Default::default() }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(<LayeredStore as FileReads>::failed_parse_count(&layer).unwrap(), 2);
        assert_eq!(Store::failed_parse_count(&layer.into_store()).unwrap(), 2);
    }

    #[test]
    fn zit_merged_failed_parse_count_drops_a_corrupt_shadowed_base_row() {
        let (dir, base) = writer("merged-failed-parse-corrupt-shadow");
        let error = ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some("parse_error".into()),
        };
        let mut e = file("e.ts", "base-e");
        e.node_count = 0;
        e.errors = Some(vec![error.clone()]);
        let mut k = file("k.ts", "base-k");
        k.errors = Some(vec![error.clone()]);
        let mut t = file("t.ts", "base-t");
        t.errors = Some(vec![error.clone()]);
        base.write_batch(&StoreBatch { files: &[e, file("c.ts", "base-c"), k, t], ..Default::default() }).unwrap();
        base.write_transaction(|rows| {
            let predicate = StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text("e.ts".into()));
            rows.update("files", BTreeMap::from([("errors".into(), TypedValue::Text(r#"oops "severity":"error""#.into()))]), &predicate)
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut c = file("c.ts", "overlay-c");
        c.errors = Some(vec![error]);
        layer.overlay.write_batch(&StoreBatch { files: &[file("e.ts", "overlay-e"), c], ..Default::default() }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(<LayeredStore as FileReads>::failed_parse_count(&layer).unwrap(), 2);
        assert_eq!(Store::failed_parse_count(&layer.into_store()).unwrap(), 2);
    }

    #[test]
    fn zit_merged_failed_parse_count_missing_symbols_cases() {
        let cases = [
            ("parse warning without nodes", 0, Language::Typescript, Some("parse_error"), 1),
            ("parse warning with nodes", 1, Language::Typescript, Some("parse_error"), 1),
            ("yaml without nodes", 0, Language::Yaml, None, 0),
            ("grammar load failure", 1, Language::Typescript, Some("parser_error"), 1),
            ("no nodes or errors", 0, Language::Typescript, None, 1),
            ("non-parse warning with nodes", 1, Language::Typescript, Some("other"), 0),
        ];
        let mut failures = Vec::new();
        for (name, nodes, language, code, expected) in cases {
            let result = std::panic::catch_unwind(|| {
                let (dir, base) = writer("merged-failed-parse-case");
                let mut marked = file("case.ts", "base");
                marked.node_count = 0;
                base.write_batch(&StoreBatch { files: &[marked], ..Default::default() }).unwrap();
                let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
                let mut record = file("case.ts", "overlay");
                record.node_count = nodes;
                record.language = language;
                record.errors = code.map(|code| vec![ExtractionError {
                    message: "extraction".into(), file_path: None, line: None, column: None,
                    severity: Severity::Warning, code: Some(code.into()),
                }]);
                layer.overlay.write_batch(&StoreBatch { files: &[record], ..Default::default() }).unwrap();
                let layered = <LayeredStore as FileReads>::failed_parse_count(&layer).unwrap();
                let handle = Store::failed_parse_count(&layer.into_store()).unwrap();
                assert_eq!((layered, handle), (expected, expected), "{name}");
            });
            if result.is_err() { failures.push(name); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_merged_files_match_the_oracle_in_path_order() {
        let f = fixture("merged-files");
        assert_eq!(f.layer.all_files().unwrap(), f.oracle.all_files().unwrap());
        assert_eq!(f.layer.all_files().unwrap().iter().map(|v| v.path.as_str()).collect::<Vec<_>>(), ["a.ts", "b.ts"]);
    }

    #[test]
    fn zit_file_by_path_honors_replacement_and_tombstone() {
        let f = fixture("merged-file-path");
        for path in ["a.ts", "b.ts", "d.ts", "missing"] {
            assert_eq!(f.layer.file_by_path(path).unwrap(), f.oracle.file_by_path(path).unwrap());
        }
        assert_eq!(f.layer.file_by_path("a.ts").unwrap().unwrap().content_hash, "new");
        assert!(f.layer.file_by_path("d.ts").unwrap().is_none());
    }

    #[test]
    fn zit_merged_file_hashes_match_the_oracle() {
        let f = fixture("merged-file-hashes");
        assert_eq!(f.layer.file_hashes().unwrap(), f.oracle.file_hashes().unwrap());
    }

    #[test]
    fn zit_merged_cobol_lookup_matches_the_oracle() {
        let f = fixture("merged-cobol");
        let mut copybook = node("copy", "MEMBER.cpy", "copy/MEMBER.cpy", 1);
        copybook.kind = NodeKind::File;
        copybook.language = Language::Cobol;
        let nodes = [copybook];
        let batch = StoreBatch { nodes: &nodes, ..Default::default() };
        f.layer.overlay.write_batch(&batch).unwrap();
        f.oracle.write_batch(&batch).unwrap();
        let found = f.layer.cobol_files_by_stem("member").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found, f.oracle.cobol_files_by_stem("member").unwrap());
    }

    #[test]
    fn zit_merged_dominant_file_matches_the_oracle() {
        let f = fixture("merged-dominant");
        let edges: Vec<_> = (10..35).map(|line| edge("new-a", "new-a", EdgeKind::Calls, Some(line))).collect();
        let batch = StoreBatch { edges: &edges, ..Default::default() };
        f.layer.overlay.write_batch(&batch).unwrap();
        f.oracle.write_batch(&batch).unwrap();
        let dominant = f.layer.dominant_file().unwrap();
        assert!(dominant.is_some());
        assert_eq!(dominant, f.oracle.dominant_file().unwrap());
    }
}
