// codechi:test rit
//! `FailedParseCountAt for Store`: the files at the given paths that `Store::failed_parse_count` counts.

mod integration {
    use std::collections::BTreeMap;

    use ::shared::{ExtractionError, Severity};
    use persistence_kit::{Column, StoragePredicate, TypedValue};

    use super::super::failed_parse_count_at::FailedParseCountAt;
    use crate::database::test_store::{file, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_store_no_extractor_counts_by_extension_at() {
        let (_dir, store) = writer("store-no-extractor-extension-at");
        let mut row = file("A.RS", "a");
        row.node_count = 0;
        row.errors = Some(vec![ExtractionError { message: "extraction".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("no_extractor".into()) }]);
        store.write_batch(&StoreBatch { files: &[row, file("clean.rs", "c")], ..Default::default() }).unwrap();
        let cases: &[(&[&str], &[(&str, usize)])] = &[
            (&[], &[]), (&["missing.rs", "clean.rs"], &[]), (&["A.RS", "A.RS", "missing.rs"], &[("rs", 1)]),
        ];
        let mut failures = Vec::new();
        for (paths, expected) in cases {
            let expected: BTreeMap<String, usize> = expected.iter().map(|(k, v)| (k.to_string(), *v)).collect();
            let actual = store.no_extractor_counts_by_extension_at(paths).unwrap();
            if actual != expected { failures.push(format!("{paths:?}: expected {expected:?}, got {actual:?}")); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_store_fallback_only_counts_by_extension_at() {
        let (_dir, store) = writer("store-fallback-extension-at");
        let mut row = file("A.RS", "a");
        row.errors = Some(vec![ExtractionError { message: "extraction".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("fallback_only".into()) }]);
        store.write_batch(&StoreBatch { files: &[row, file("clean.rs", "c")], ..Default::default() }).unwrap();
        let cases: &[(&[&str], &[(&str, usize)])] = &[
            (&[], &[]), (&["missing.rs", "clean.rs"], &[]), (&["A.RS", "A.RS", "missing.rs"], &[("rs", 1)]),
        ];
        let mut failures = Vec::new();
        for (paths, expected) in cases {
            let expected: BTreeMap<String, usize> = expected.iter().map(|(k, v)| (k.to_string(), *v)).collect();
            let actual = store.fallback_only_counts_by_extension_at(paths).unwrap();
            if actual != expected { failures.push(format!("{paths:?}: expected {expected:?}, got {actual:?}")); }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_store_fallback_only_count_at() {
        let (_dir, store) = writer("store-fallback-only-count-at");
        let error = |code: &str| ExtractionError {
            message: "extraction".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some(code.into()),
        };
        let mut marked = file("marked.ts", "marked");
        marked.errors = Some(vec![error("fallback_only")]);
        let mut parse = file("parse.ts", "parse");
        parse.errors = Some(vec![error("fallback_only"), error("parse_error")]);
        let mut no_extractor = file("no-extractor.ts", "no-extractor");
        no_extractor.node_count = 0;
        no_extractor.errors = Some(vec![error("fallback_only"), error("no_extractor")]);
        store.write_batch(&StoreBatch { files: &[marked, parse, no_extractor], ..Default::default() }).unwrap();
        let cases: [(&[&str], usize); 5] = [
            (&[], 0), (&["missing.ts"], 0), (&["parse.ts"], 0),
            (&["no-extractor.ts"], 0), (&["marked.ts", "marked.ts", "missing.ts"], 1),
        ];
        let mut failures = Vec::new();
        for (paths, expected) in cases {
            match store.fallback_only_count_at(paths) {
                Ok(count) if count == expected => {},
                other => failures.push(format!("{paths:?}: expected {expected}, got {other:?}")),
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_store_no_extractor_count_at() {
        let (_dir, store) = writer("store-no-extractor-count-at");
        let error = |code: &str| ExtractionError {
            message: "extraction".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some(code.into()),
        };
        let mut none = file("none.ts", "none");
        none.node_count = 0;
        none.errors = Some(vec![error("no_extractor")]);
        let mut both = file("both.ts", "both");
        both.node_count = 0;
        both.errors = Some(vec![error("no_extractor"), error("parse_error")]);
        store.write_batch(&StoreBatch { files: &[none, both, file("lines.ts", "lines")], ..Default::default() }).unwrap();
        let cases: [(&[&str], usize); 3] = [
            (&[], 0),
            (&["lines.ts", "both.ts", "missing.ts"], 0),
            (&["none.ts", "none.ts", "lines.ts"], 1),
        ];
        let mut failures = Vec::new();
        for (paths, expected) in cases {
            match store.no_extractor_count_at(paths) {
                Ok(count) if count == expected => {},
                other => failures.push(format!("{paths:?}: expected {expected}, got {other:?}")),
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }

    #[test]
    fn zit_store_failed_parse_count_at() {
        let (_dir, store) = writer("store-failed-parse-count-at");
        let error = |severity| ExtractionError {
            message: "parse".into(), file_path: None, line: None, column: None, severity, code: Some("parse_error".into()),
        };
        let mut failed = file("error.ts", "error");
        failed.errors = Some(vec![error(Severity::Warning)]);
        let mut warning = file("warning.ts", "warning");
        warning.errors = Some(vec![ExtractionError { code: Some("other".into()), ..error(Severity::Warning) }]);
        let mut corrupt = file("corrupt.ts", "corrupt");
        corrupt.node_count = 0;
        let files = [failed, warning, corrupt, file("notjson.ts", "notjson")];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        store.write_transaction(|rows| {
            for (path, errors) in [("corrupt.ts", r#"oops "severity":"error""#), ("notjson.ts", "not json")] {
                let predicate = StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text(path.into()));
                rows.update("files", BTreeMap::from([("errors".into(), TypedValue::Text(errors.into()))]), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(())
        }).unwrap();
        // The corrupt row decodes as no errors and counts because it has no nodes.
        let cases: [(&[&str], usize); 3] = [
            (&[], 0),
            (&["warning.ts", "notjson.ts", "missing.ts"], 0),
            (&["error.ts", "corrupt.ts", "warning.ts"], 2),
        ];
        for (paths, expected) in cases {
            assert_eq!(store.failed_parse_count_at(paths).unwrap(), expected, "{paths:?}");
        }
    }
}
