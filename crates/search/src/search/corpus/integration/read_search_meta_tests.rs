// codechi:test rit
use std::collections::BTreeMap;

use persistence_kit::{Storage, TypedValue};

use super::super::corpus_test_support::format_one_sidecar;
use super::super::read_search_meta::read_search_meta;
use super::super::search_schema::search_schema;
use super::super::sidecar_storage::sidecar_storage;
use ::shared::test_support::TempDir;

#[test]
fn a_sidecar_without_the_row_has_no_meta() {
    let dir = TempDir::new("search-meta-none");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    assert_eq!(
        read_search_meta(storage.row_store().as_ref()).unwrap(),
        None
    );
}

#[test]
fn a_row_without_a_store_revision_or_with_a_null_one_has_none() {
    let dir = TempDir::new("search-meta-format-one");
    let sidecar = dir.join("s.db");
    format_one_sidecar(&sidecar);
    let storage = sidecar_storage(&sidecar, 1.0).unwrap();
    let meta = read_search_meta(storage.row_store().as_ref())
        .unwrap()
        .unwrap();
    assert_eq!((meta.documents, meta.store_revision), (2, None));

    let dir = TempDir::new("search-meta-null");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let mut values = meta_values();
    values.insert("store_revision".to_string(), TypedValue::Null);
    rows.insert("search_meta", values).unwrap();
    assert_eq!(
        read_search_meta(rows.as_ref())
            .unwrap()
            .unwrap()
            .store_revision,
        None
    );
}

#[test]
fn a_negative_store_revision_is_an_error_naming_the_column() {
    let dir = TempDir::new("search-meta-negative");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let mut values = meta_values();
    values.insert("store_revision".to_string(), TypedValue::Int(-1));
    rows.insert("search_meta", values).unwrap();
    let err = read_search_meta(rows.as_ref()).unwrap_err();
    assert!(err.contains("search_meta.store_revision"), "{err}");
}

#[test]
fn the_stamp_basis_is_set_only_by_a_one() {
    let dir = TempDir::new("search-meta-basis-format-one");
    let sidecar = dir.join("s.db");
    format_one_sidecar(&sidecar);
    let storage = sidecar_storage(&sidecar, 1.0).unwrap();
    let meta = read_search_meta(storage.row_store().as_ref()).unwrap().unwrap();
    assert!(!meta.content_basis, "no stamp_basis column");

    let cases: [(&str, Option<TypedValue>, Result<bool, ()>); 4] = [
        ("absent from the row", None, Ok(false)),
        ("null", Some(TypedValue::Null), Ok(false)),
        ("one", Some(TypedValue::Int(1)), Ok(true)),
        ("two", Some(TypedValue::Int(2)), Err(())),
    ];
    for (label, stamp_basis, expected) in cases {
        let dir = TempDir::new("search-meta-basis");
        let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
        storage.open(&search_schema()).unwrap();
        let rows = storage.row_store();
        let mut values = meta_values();
        if let Some(value) = stamp_basis {
            values.insert("stamp_basis".to_string(), value);
        }
        rows.insert("search_meta", values).unwrap();
        match (read_search_meta(rows.as_ref()), expected) {
            (Ok(meta), Ok(basis)) => assert_eq!(meta.unwrap().content_basis, basis, "{label}"),
            (Err(err), Err(())) => assert!(err.contains("search_meta.stamp_basis"), "{label}: {err}"),
            (got, _) => panic!("{label}: {got:?}"),
        }
    }
}

/// A `search_meta` row of zeros but its id, without `store_revision`.
fn meta_values() -> BTreeMap<String, TypedValue> {
    let int = TypedValue::Int;
    BTreeMap::from([
        ("id".to_string(), int(1)),
        ("documents".to_string(), int(0)),
        ("total_tokens".to_string(), int(0)),
        ("base_generation".to_string(), int(0)),
        ("delta_generation".to_string(), int(0)),
    ])
}

#[test]
fn a_column_of_another_type_is_an_error_naming_the_table() {
    let dir = TempDir::new("search-meta-bad");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let int = TypedValue::Int;
    let values = BTreeMap::from([
        ("id".to_string(), int(1)),
        ("documents".to_string(), TypedValue::Text("many".into())),
        ("total_tokens".to_string(), int(0)),
        ("base_generation".to_string(), int(0)),
        ("delta_generation".to_string(), int(0)),
    ]);
    let rows = storage.row_store();
    rows.insert("search_meta", values).unwrap();
    let err = read_search_meta(rows.as_ref()).unwrap_err();
    // The Kit refuses the text in a declared integer column, or hands it back and `row_int` refuses it.
    assert!(err.contains("search_meta"), "{err}");
}
