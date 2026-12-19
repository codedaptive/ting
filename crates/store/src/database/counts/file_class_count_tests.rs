use crate::database::test_store::{file, writer};
use crate::test_dir::TestDir;
use crate::{Store, StoreBatch};
use shared::{ExtractionError, Language, Severity};

pub(super) fn class_store(label: &str) -> (TestDir, Store) {
    let (dir, store) = writer(label);
    let rows = [
        ("null.ts", 0, None),
        ("empty.ts", 0, Some("")),
        ("healthy.ts", 2, None),
        ("parser.yaml", 0, Some("parser_error")),
        ("parse.ts", 2, Some("parse_error")),
        ("zero.ts", 0, Some("parse_error")),
        ("skip.yaml", 0, Some("parse_error")),
        ("error.ts", 0, Some("error no_extractor")),
        ("error-nodes.ts", 1, Some("error")),
        ("none.ts", 0, Some("no_extractor")),
        ("fallback.ts", 0, Some("fallback_only")),
        ("large.ts", 0, Some("size_exceeded")),
        ("large.yaml", 0, Some("size_exceeded error")),
        ("large-nodes.ts", 1, Some("size_exceeded")),
        ("all.ts", 0, Some("size_exceeded fallback_only no_extractor")),
        ("both.ts", 0, Some("size_exceeded fallback_only")),
        ("nodes.ts", 2, Some("no_extractor fallback_only")),
        ("broken.ts", 1, Some("fallback_only no_extractor parser_error")),
        ("lookalike.ts", 0, Some("noXextractor")),
        ("message.ts", 0, Some("warning")),
    ];
    let files = rows.map(|(path, nodes, codes)| {
        let mut record = file(path, path);
        record.node_count = nodes;
        if path.ends_with(".yaml") {
            record.language = Language::Yaml;
        }
        record.errors = codes.map(|codes| {
            codes.split_whitespace().map(|code| ExtractionError {
                message: r#"literal "code":"no_extractor""#.into(),
                file_path: None,
                line: None,
                column: None,
                severity: if code == "error" { Severity::Error } else { Severity::Warning },
                code: Some(code.into()),
            }).collect()
        });
        record
    });
    store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    (dir, store)
}

mod integration {
    use super::class_store;
    use super::super::file_class_count::file_class_count;
    use crate::database::query::text_eq::text_eq;

    #[test]
    fn zit_file_class_count_intersects_the_class_and_paths() {
        let (_dir, store) = class_store("file-class-count");
        for (path, expected) in [(None, 3), (Some("skip.yaml"), 1), (Some("null.ts"), 0)] {
            let class = text_eq("files", "language", "yaml");
            let scope = path.map(|p| text_eq("files", "path", p));
            assert_eq!(file_class_count(&store, class, scope).unwrap(), expected, "{path:?}");
        }
    }
}
