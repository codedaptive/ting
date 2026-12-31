// codechi:test zit
use shared::{ExtractionError, FileRecord, Language, Severity};

use crate::database::test_store::file;

pub(in crate::database) fn health_cases() -> Vec<FileRecord> {
    let error = |code: &str, severity| Some(vec![ExtractionError {
        message: "extraction".into(), file_path: None, line: None, column: None,
        severity, code: Some(code.into()),
    }]);
    [
        ("z.ts", 1, error("parser_error", Severity::Warning)),
        ("b.ts", 0, None),
        ("a.ts", 0, Some(vec![])),
        ("y.ts", 0, error("other", Severity::Error)),
        ("c.ts", 1, error("parse_error", Severity::Warning)),
        ("ok.ts", 1, None),
        ("config.yaml", 0, None),
    ].into_iter().map(|(path, node_count, errors)| FileRecord {
        node_count,
        errors,
        language: if path == "config.yaml" { Language::Yaml } else { Language::Typescript },
        ..file(path, path)
    }).collect()
}

mod integration {
    use crate::database::test_store::writer;
    use crate::{FileReads, StoreBatch};

    #[test]
    fn zit_status_reads_index_health() {
        let (_dir, store) = writer("index-health");
        store.write_batch(&StoreBatch { files: &super::health_cases(), ..Default::default() }).unwrap();
        let health = FileReads::index_health(&store).unwrap();
        assert_eq!(health.needs_reindex, ["a.ts", "b.ts", "z.ts"]);
        assert_eq!(health.parse_errors, ["c.ts", "y.ts"]);
    }
}
