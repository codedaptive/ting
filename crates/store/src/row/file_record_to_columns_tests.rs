// codechi:test rit
//! `file_record_to_columns`: the fork's upsert conventions for `files`.

use super::{file_record_to_columns, ColumnSource, SqlValue};
use ::shared::ExtractionError;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Severity;

pub(super) fn bare_file() -> FileRecord {
    FileRecord {
        path: "src/a.rs".into(),
        content_hash: "abc".into(),
        language: Language::Rust,
        size: 120,
        modified_at: 10,
        indexed_at: 20,
        node_count: 4,
        errors: None,
        test_level: None,
        generated: None,
        reads_env: None,
    }
}

#[test]
fn writes_every_column_of_the_table() {
    let names: Vec<&str> = file_record_to_columns(&bare_file())
        .expect("encodes")
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "path",
            "content_hash",
            "language",
            "size",
            "modified_at",
            "indexed_at",
            "node_count",
            "errors",
            "generated",
            "test_level"
        ]
    );
}

#[test]
fn the_generated_flag_is_always_written() {
    for (generated, stored) in [(None, 0), (Some(false), 0), (Some(true), 1)] {
        let columns = file_record_to_columns(&FileRecord {
            generated,
            ..bare_file()
        })
        .expect("encodes");
        assert_eq!(
            columns.as_slice().column("generated"),
            Some(&SqlValue::Integer(stored))
        );
    }
}

#[test]
fn errors_are_json_with_camel_case_keys() {
    let error = ExtractionError {
        message: "bad".into(),
        file_path: Some("src/a.rs".into()),
        line: Some(3),
        column: None,
        severity: Severity::Error,
        code: None,
    };
    let columns = file_record_to_columns(&FileRecord {
        errors: Some(vec![error]),
        ..bare_file()
    })
    .expect("encodes");
    assert_eq!(
        columns.as_slice().column("errors"),
        Some(&SqlValue::Text(
            r#"[{"message":"bad","filePath":"src/a.rs","line":3,"severity":"error"}]"#.into()
        ))
    );
    assert_eq!(
        file_record_to_columns(&bare_file())
            .expect("encodes")
            .as_slice()
            .column("errors"),
        Some(&SqlValue::Null)
    );
}

#[test]
fn a_size_past_i64_is_written_as_the_largest_integer() {
    let columns = file_record_to_columns(&FileRecord {
        size: u64::MAX,
        ..bare_file()
    })
    .expect("encodes");
    assert_eq!(
        columns.as_slice().column("size"),
        Some(&SqlValue::Integer(i64::MAX))
    );
}
