use persistence_kit::TypedValue;
use shared_model::{FileRecord, Language, UnresolvedReference};
use store_row::*;

#[test]
fn values_keep_their_storage_classes() {
    assert!(storage_values(vec![]).is_empty());
    let values = storage_values(vec![
        ("a", SqlValue::Null),
        ("b", SqlValue::Integer(i64::MIN)),
        ("c", SqlValue::Real(1.25)),
        ("d", SqlValue::Text("hi".into())),
    ]);
    assert_eq!(values["a"], TypedValue::Null);
    assert_eq!(values["b"], TypedValue::Int(i64::MIN));
    assert_eq!(values["c"], TypedValue::Float(1.25));
    assert_eq!(values["d"], TypedValue::Text("hi".into()));
}

#[test]
fn reference_defaults_and_row_identity() {
    let r = UnresolvedReference { row_id: Some(2), candidates: Some(vec!["hi".into()]), ..Default::default() };
    let mut columns = unresolved_reference_to_columns(&r).unwrap();
    assert_eq!(columns.column("id"), None);
    let decoded = unresolved_reference_from_row(&columns[..]).unwrap();
    assert_eq!(decoded.language, Some(Language::Unknown));
    assert_eq!(decoded.file_path.as_deref(), Some(""));
    assert_eq!(decoded.candidates, r.candidates);
    assert_eq!(decoded.row_id, None);
    columns.push(("id", SqlValue::Integer(5)));
    columns.iter_mut().find(|(k, _)| *k == "candidates").unwrap().1 = SqlValue::Text("bad".into());
    let decoded = unresolved_reference_from_row(&columns[..]).unwrap();
    assert_eq!(decoded.row_id, Some(5));
    assert_eq!(decoded.candidates, None);
}

#[test]
fn file_size_and_legacy_columns() {
    let file = FileRecord {
        path: "src/main.rs".into(),
        content_hash: "a".into(),
        size: u64::MAX,
        language: Language::Rust,
        modified_at: 1,
        indexed_at: 2,
        errors: None,
        generated: Some(true),
        node_count: 1,
    };
    let mut columns = file_record_to_columns(&file).unwrap();
    let read = file_record_from_row(&columns[..]).unwrap();
    assert_eq!(read, FileRecord { size: i64::MAX as u64, ..file });
    columns.retain(|(k, _)| *k != "generated");
    columns.iter_mut().find(|(k, _)| *k == "errors").unwrap().1 = SqlValue::Text("bad".into());
    let read = file_record_from_row(&columns[..]).unwrap();
    assert_eq!((read.generated, read.errors), (Some(false), None));
    columns.iter_mut().find(|(k, _)| *k == "size").unwrap().1 = SqlValue::Integer(-1);
    assert!(matches!(file_record_from_row(&columns[..]), Err(RowError::OutOfRange { column: "size", .. })));
}

#[test]
fn required_text_distinguishes_missing_and_null() {
    let row = [("name", SqlValue::Text("α".into())), ("empty", SqlValue::Text(String::new()))];
    assert_eq!(text(&row[..], "name").unwrap(), "α");
    assert_eq!(text(&row[..], "empty").unwrap(), "");
    assert_eq!(text(&row[..], "absent"), Err(RowError::MissingColumn { column: "absent" }));
    for value in [SqlValue::Null, SqlValue::Integer(1), SqlValue::Real(0.5)] {
        let map = std::collections::BTreeMap::from([("name".to_owned(), value.clone())]);
        assert_eq!(text(&map, "name"), Err(RowError::WrongType { column: "name", expected: "text", found: value }));
    }
}
