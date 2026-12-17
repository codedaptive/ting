// codechi:test zit
use super::check_begin_meta::check_begin_meta;
use crate::search::corpus::search_meta::SearchMeta;
use crate::search::corpus::search_schema::search_schema;
use crate::search::corpus::write_search_meta::write_search_meta;
use persistence_kit::{inmemory::InMemoryStorage, RowKey, Storage};

fn storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(RowKey::nil());
    storage.open(&search_schema()).unwrap();
    storage
}

fn begin() -> SearchMeta {
    SearchMeta {
        documents: 2,
        total_tokens: 5,
        base_generation: 4,
        delta_generation: 8,
        store_revision: Some(9),
        content_basis: true,
    }
}

#[test]
fn zut_equal_meta_is_accepted() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &begin()).unwrap();
    assert_eq!(check_begin_meta(rows.as_ref(), &begin()), Ok(()));
}

#[test]
fn zut_missing_meta_matches_default() {
    let storage = storage();
    assert_eq!(check_begin_meta(storage.row_store().as_ref(), &SearchMeta::default()), Ok(()));
}

#[test]
fn zut_different_documents_are_refused() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &SearchMeta { documents: 3, ..begin() }).unwrap();
    assert!(check_begin_meta(rows.as_ref(), &begin()).unwrap_err().contains("changed under the batch"));
}

#[test]
fn zut_different_total_tokens_are_refused() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &SearchMeta { total_tokens: 6, ..begin() }).unwrap();
    assert!(check_begin_meta(rows.as_ref(), &begin()).unwrap_err().contains("changed under the batch"));
}

#[test]
fn zut_different_base_generation_is_refused() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &SearchMeta { base_generation: 5, ..begin() }).unwrap();
    assert!(check_begin_meta(rows.as_ref(), &begin()).unwrap_err().contains("changed under the batch"));
}

#[test]
fn zut_different_delta_generation_is_refused() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &SearchMeta { delta_generation: 9, ..begin() }).unwrap();
    assert!(check_begin_meta(rows.as_ref(), &begin()).unwrap_err().contains("changed under the batch"));
}

#[test]
fn zut_different_store_revision_is_refused() {
    let storage = storage();
    let rows = storage.row_store();
    write_search_meta(rows.as_ref(), &SearchMeta { store_revision: Some(10), ..begin() }).unwrap();
    assert!(check_begin_meta(rows.as_ref(), &begin()).unwrap_err().contains("changed under the batch"));
}
