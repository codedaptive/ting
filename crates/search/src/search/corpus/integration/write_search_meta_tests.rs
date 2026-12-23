// codechi:test rit
use persistence_kit::{Storage, TypedValue};

use super::super::read_search_meta::read_search_meta;
use super::super::search_meta::SearchMeta;
use super::super::search_schema::search_schema;
use super::super::sidecar_storage::sidecar_storage;
use super::super::write_search_meta::write_search_meta;
use ::shared::test_support::TempDir;

#[test]
fn the_row_written_is_the_row_read_and_a_second_write_replaces_it() {
    let dir = TempDir::new("search-meta");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), None);
    let mut meta = SearchMeta {
        documents: 3,
        total_tokens: 40,
        base_generation: 2,
        delta_generation: 5,
        store_revision: None,
        content_basis: false,
    };
    write_search_meta(rows.as_ref(), &meta).unwrap();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), Some(meta));
    meta.delta_generation = 6;
    meta.store_revision = Some(i64::MAX as u64);
    write_search_meta(rows.as_ref(), &meta).unwrap();
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), Some(meta));
    assert_eq!(rows.count("search_meta", None).unwrap(), 1);
}

#[test]
fn the_stamp_basis_is_written_as_one_or_null_and_read_back() {
    let cases = [(true, TypedValue::Int(1)), (false, TypedValue::Null)];
    for (content_basis, stored) in cases {
        let dir = TempDir::new("search-meta-basis");
        let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
        storage.open(&search_schema()).unwrap();
        let rows = storage.row_store();
        let meta = SearchMeta {
            store_revision: Some(7),
            content_basis,
            ..SearchMeta::default()
        };
        write_search_meta(rows.as_ref(), &meta).unwrap();
        let found = rows.query("search_meta", None, &[], None, None).unwrap();
        let column = found[0].get("stamp_basis").cloned().unwrap_or(TypedValue::Null);
        assert_eq!(column, stored, "{content_basis}");
        assert_eq!(read_search_meta(rows.as_ref()).unwrap(), Some(meta), "{content_basis}");
    }
}

#[test]
fn a_store_revision_past_sqlites_integers_is_refused_and_writes_nothing() {
    let dir = TempDir::new("search-meta-huge");
    let storage = sidecar_storage(&dir.join("s.db"), 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    let rows = storage.row_store();
    let meta = SearchMeta {
        store_revision: Some(i64::MAX as u64 + 1),
        ..SearchMeta::default()
    };
    let err = write_search_meta(rows.as_ref(), &meta).unwrap_err();
    assert!(err.contains("store revision"), "{err}");
    assert_eq!(read_search_meta(rows.as_ref()).unwrap(), None);
}
