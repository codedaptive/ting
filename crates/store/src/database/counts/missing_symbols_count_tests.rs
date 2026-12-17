// codechi:test rit
mod integration {
    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use shared::{ExtractionError, Language, Severity};
    use super::super::missing_symbols_count::missing_symbols_count;
    use crate::database::test_store::{file, writer};
    use crate::StoreBatch;

    fn path_is(path: &str) -> StoragePredicate {
        StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text(path.into()))
    }

    #[test]
    fn zit_missing_symbols_count_counts_the_marked_rows_of_the_matching_paths() {
        let (_dir, store) = writer("missing-symbols-count");
        let mut empty = file("empty.ts", "h-empty");
        empty.node_count = 0;
        let mut parse = file("parse.ts", "h-parse");
        parse.errors = Some(vec![ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None,
            severity: Severity::Warning, code: Some("parse_error".into()),
        }]);
        let mut yaml = file("notes.yaml", "h-yaml");
        yaml.node_count = 0;
        yaml.language = Language::Yaml;
        let files = [file("lines.ts", "h-lines"), empty, parse, yaml];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        let cases = [
            ("every row", None, 2),
            ("one marked path", Some(path_is("parse.ts")), 1),
            ("unmarked paths", Some(StoragePredicate::Or(vec![path_is("lines.ts"), path_is("notes.yaml")])), 0),
        ];
        let mut failures = Vec::new();
        for (name, paths, expected) in cases {
            match missing_symbols_count(&store, paths) {
                Ok(count) if count == expected => {}
                other => failures.push(format!("{name}: {other:?}")),
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
