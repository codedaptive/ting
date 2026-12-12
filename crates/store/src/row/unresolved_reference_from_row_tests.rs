//! `unresolved_reference_from_row`: the fork's `SELECT * FROM unresolved_refs` readers, and round trips.

use super::unresolved_reference_to_columns_tests::bare_reference;
use super::{unresolved_reference_from_row, unresolved_reference_to_columns, SqlValue};
use ::shared::Language;
use ::shared::UnresolvedReference;

/// The row the database holds after inserting `reference`: its id and the column defaults added.
fn stored(reference: &UnresolvedReference, id: i64) -> Vec<(&'static str, SqlValue)> {
    let mut columns = vec![("id", SqlValue::Integer(id))];
    columns.extend(unresolved_reference_to_columns(reference).expect("encodes"));
    columns.push(("status", SqlValue::Text("pending".into())));
    columns.push(("name_tail", SqlValue::Text(String::new())));
    columns
}

#[test]
fn a_fully_set_reference_round_trips_with_its_row_id() {
    let reference = UnresolvedReference {
        file_path: Some("src/router.tsx".into()),
        language: Some(Language::Tsx),
        candidates: Some(vec!["Team".into(), "pages::Team".into()]),
        type_line: Some(11),
        type_column: Some(6),
        ..bare_reference()
    };
    let read = unresolved_reference_from_row(stored(&reference, 42).as_slice());
    assert_eq!(
        read,
        Ok(UnresolvedReference {
            row_id: Some(42),
            ..reference
        })
    );
}

#[test]
fn a_version_nine_row_has_no_type_position() {
    let mut columns = stored(&bare_reference(), 1);
    columns.retain(|(name, _)| !matches!(*name, "type_line" | "type_col"));
    let read = unresolved_reference_from_row(columns.as_slice()).unwrap();
    assert_eq!((read.type_line, read.type_column), (None, None));
}

#[test]
fn defaults_read_back_as_written() {
    // The fork reads `file_path` and `language` straight from the row: '' and 'unknown', not undefined.
    let read = unresolved_reference_from_row(stored(&bare_reference(), 1).as_slice())
        .expect("a valid row");
    assert_eq!(read.file_path.as_deref(), Some(""));
    assert_eq!(read.language, Some(Language::Unknown));
    assert_eq!(read.row_id, Some(1));
}

#[test]
fn a_row_selected_without_its_id_has_no_row_id() {
    let columns = unresolved_reference_to_columns(&bare_reference()).expect("encodes");
    assert_eq!(
        unresolved_reference_from_row(columns.as_slice()).map(|r| r.row_id),
        Ok(None)
    );
}

#[test]
fn candidates_that_do_not_parse_read_as_none() {
    let mut columns = stored(&bare_reference(), 1);
    columns[6].1 = SqlValue::Text("[\"a\",".into());
    assert_eq!(
        unresolved_reference_from_row(columns.as_slice()).map(|r| r.candidates),
        Ok(None)
    );
}
