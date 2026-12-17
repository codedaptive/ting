use graph_data::StoreBatch;
use shared::test_support::TempDir;
use shared_model::{ExtractionError, FileRecord, Language, Severity};
use store_connection::Database;
use store_counts::*;
fn marked(path: &str, nodes: u32, codes: &[&str]) -> FileRecord {
    let errors = codes
        .iter()
        .map(|code| ExtractionError {
            message: "extraction".into(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Warning,
            code: Some((*code).into()),
        })
        .collect();
    FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language: Language::Typescript,
        size: 10,
        modified_at: 1,
        indexed_at: 2,
        node_count: nodes,
        errors: Some(errors),
        generated: None,
    }
}
#[test]
fn overlapping_diagnostics_count_once_in_priority_order() {
    let dir = TempDir::new("diagnostics");
    let db = Database::open_writer(&dir.join("index.db")).unwrap();
    let files = [
        marked("bad.ts", 0, &["parse_error", "fallback_only", "no_extractor", "size_exceeded"]),
        marked("unknown.TS", 0, &["fallback_only", "no_extractor", "size_exceeded"]),
        marked("fallback.Ts", 1, &["fallback_only", "fallback_only"]),
        marked("LICENSE", 0, &["fallback_only", "size_exceeded"]),
        marked("huge.ts", 0, &["size_exceeded"]),
    ];
    store_writes::write_batch(&db, &StoreBatch { files: &files, ..Default::default() }).unwrap();
    assert_eq!(failed_parse_count(&db).unwrap(), 1);
    assert_eq!(no_extractor_count(&db).unwrap(), 1);
    assert_eq!(fallback_only_count(&db).unwrap(), 2);
    assert_eq!(fallback_only_counts_by_extension(&db).unwrap(), [("ts".into(), 1)].into());
    assert_eq!(size_exceeded_paths(&db).unwrap(), ["huge.ts"]);
}

#[test]
fn extension_counts_merge_without_losing_either_side() {
    let mut counts = [("rs".into(), 2), ("c".into(), 1)].into();
    merge_extension_counts(&mut counts, Default::default());
    assert_eq!(counts.len(), 2);
    merge_extension_counts(&mut counts, [("rs".into(), 1), ("go".into(), 3)].into());
    assert_eq!(counts, [("rs".into(), 3), ("c".into(), 1), ("go".into(), 3)].into());
}
