// codechi:test rit
//! `file_record_from_row`: the fork's `rowToFileRecord`, and round trips through `file_record_to_columns`.

use super::file_record_to_columns_tests::bare_file;
use super::{file_record_from_row, file_record_to_columns, SqlValue};
use ::shared::ExtractionError;
use ::shared::FileRecord;
use ::shared::Severity;

#[test]
fn a_record_round_trips() {
    let error = ExtractionError {
        message: "warned".into(),
        file_path: None,
        line: Some(1),
        column: Some(2),
        severity: Severity::Warning,
        code: Some("W1".into()),
    };
    let record = FileRecord {
        errors: Some(vec![error]),
        generated: Some(true),
        test_level: Some("zut-2".into()),
        ..bare_file()
    };
    assert_eq!(
        file_record_from_row(file_record_to_columns(&record).expect("encodes").as_slice()),
        Ok(record)
    );
}

#[test]
fn an_unset_generated_flag_reads_back_as_false() {
    let read = file_record_from_row(
        file_record_to_columns(&bare_file())
            .expect("encodes")
            .as_slice(),
    )
    .expect("a valid row");
    assert_eq!(
        read,
        FileRecord {
            generated: Some(false),
            ..bare_file()
        }
    );
}

#[test]
fn errors_that_do_not_parse_read_as_none() {
    for value in ["", "[{", "[{\"message\":\"no severity\"}]"] {
        let mut columns = file_record_to_columns(&bare_file()).expect("encodes");
        columns[7].1 = SqlValue::Text(value.into());
        assert_eq!(
            file_record_from_row(columns.as_slice()).map(|f| f.errors),
            Ok(None),
            "{value:?}"
        );
    }
}
