// codechi:test zit
mod integration {
    use std::collections::BTreeMap;

    use ::shared::{EdgeKind, ExtractionError, Language, NodeKind, Severity};
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use crate::database::test_store::{edge, file, node, seeded, writer};
    use crate::{DominantFileResult, FileReads, Store, StoreBatch, StoreError};

    #[test]
    fn zit_store_no_extractor_counts_by_extension_forwarding() {
        let (_dir, store) = writer("forward-no-extractor-extensions");
        let mut row = file("A.RS", "a");
        row.node_count = 0;
        row.errors = Some(vec![ExtractionError { message: "extraction".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("no_extractor".into()) }]);
        store.write_batch(&StoreBatch { files: &[row, file("clean.rs", "c")], ..Default::default() }).unwrap();
        assert_eq!(<Store as FileReads>::no_extractor_counts_by_extension(&store).unwrap(), BTreeMap::from([("rs".into(), 1)]));
    }

    #[test]
    fn zit_store_fallback_only_counts_by_extension_forwarding() {
        let (_dir, store) = writer("forward-fallback-extensions");
        let mut row = file("A.RS", "a");
        row.errors = Some(vec![ExtractionError { message: "extraction".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("fallback_only".into()) }]);
        store.write_batch(&StoreBatch { files: &[row, file("clean.rs", "c")], ..Default::default() }).unwrap();
        assert_eq!(<Store as FileReads>::fallback_only_counts_by_extension(&store).unwrap(), BTreeMap::from([("rs".into(), 1)]));
    }

    #[test]
    fn zit_failed_parse_count_missing_symbols_cases() {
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
                let (_dir, store) = writer("failed-parse-count-case");
                let mut record = file("case.ts", "hash");
                record.node_count = nodes;
                record.language = language;
                record.errors = code.map(|code| vec![ExtractionError {
                    message: "extraction".into(), file_path: None, line: None, column: None,
                    severity: Severity::Warning, code: Some(code.into()),
                }]);
                store.write_batch(&StoreBatch { files: &[record], ..Default::default() }).unwrap();
                assert_eq!(<Store as FileReads>::failed_parse_count(&store).unwrap(), expected, "{name}");
            });
            if result.is_err() { failures.push(name); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_failed_parse_count_prefilter_keeps_missing_symbols() {
        let (_dir, store) = writer("failed-parse-prefilter");
        let mut empty = file("empty.ts", "empty");
        empty.node_count = 0;
        empty.errors = Some(vec![]);
        let mut malformed = file("malformed.ts", "malformed");
        malformed.node_count = 0;
        let mut warning = file("warning.ts", "warning");
        warning.errors = Some(vec![ExtractionError {
            message: "parse".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some("parse_error".into()),
        }]);
        let files = [empty, malformed, file("malformed-nodes.ts", "nodes"), warning, file("clean.ts", "clean")];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        store.write_transaction(|rows| {
            for path in ["malformed.ts", "malformed-nodes.ts"] {
                let predicate = StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text(path.into()));
                rows.update("files", BTreeMap::from([("errors".into(), TypedValue::Text("not json".into()))]), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(())
        }).unwrap();
        // Empty and malformed errors decode as no errors, so the two rows without nodes count (as needing a
        // re-index), and so does the warning row with a `parse_error`.
        assert_eq!(<Store as FileReads>::failed_parse_count(&store).unwrap(), 3);
    }

    #[test]
    fn zit_all_files_returns_the_indexed_paths() {
        let (_dir, store) = seeded("layer-all-files");
        let mut paths: Vec<_> = <Store as FileReads>::all_files(&store).unwrap().into_iter().map(|file| file.path).collect();
        paths.sort();
        assert_eq!(paths, ["a.ts", "b.ts"]);
        let (_empty_dir, empty) = writer("layer-all-files-empty");
        assert!(<Store as FileReads>::all_files(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_file_by_path_returns_the_record_or_none() {
        let (_dir, store) = seeded("layer-file-path");
        let found = <Store as FileReads>::file_by_path(&store, "a.ts").unwrap().unwrap();
        assert_eq!((found.path.as_str(), found.content_hash.as_str()), ("a.ts", "ha"));
        assert!(<Store as FileReads>::file_by_path(&store, "missing").unwrap().is_none());
    }

    #[test]
    fn zit_file_hashes_returns_paths_and_hashes() {
        let (_dir, store) = seeded("layer-file-hashes");
        let mut hashes = <Store as FileReads>::file_hashes(&store).unwrap();
        hashes.sort();
        assert_eq!(hashes, [("a.ts".into(), "ha".into()), ("b.ts".into(), "hb".into())]);
        let (_empty_dir, empty) = writer("layer-file-hashes-empty");
        assert!(<Store as FileReads>::file_hashes(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_cobol_files_by_stem_finds_copybooks() {
        let (_dir, store) = writer("layer-cobol");
        let mut copybook = node("copy", "MEMBER.cpy", "copy/MEMBER.cpy", 1);
        copybook.kind = NodeKind::File;
        copybook.language = Language::Cobol;
        store.write_batch(&StoreBatch { nodes: &[copybook], ..Default::default() }).unwrap();
        let found = <Store as FileReads>::cobol_files_by_stem(&store, "member").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "copy");
        assert!(<Store as FileReads>::cobol_files_by_stem(&store, "other").unwrap().is_empty());
    }

    #[test]
    fn zit_dominant_file_returns_the_useful_file_or_none() {
        let (_dir, store) = writer("layer-dominant");
        assert_eq!(<Store as FileReads>::dominant_file(&store).unwrap(), None);
        let nodes = [node("s", "source", "core.ts", 1), node("t", "target", "core.ts", 2)];
        let edges: Vec<_> = (1..=25).map(|line| edge("s", "t", EdgeKind::Calls, Some(line))).collect();
        store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &[file("core.ts", "h")], ..Default::default() }).unwrap();
        assert_eq!(<Store as FileReads>::dominant_file(&store).unwrap(), Some(DominantFileResult { file_path: "core.ts".into(), edge_count: 25, next_edge_count: 0 }));
    }
}
