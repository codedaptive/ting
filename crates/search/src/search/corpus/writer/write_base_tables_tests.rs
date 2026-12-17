// codechi:test rit
use super::write_base_tables::write_base_tables;
use crate::search::corpus::doc_row::doc_row;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::search_meta::SearchMeta;

pub(super) fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

fn memory_storage() -> persistence_kit::inmemory::InMemoryStorage {
    use persistence_kit::{RowKey, Storage};
    let storage = persistence_kit::inmemory::InMemoryStorage::with_estate(RowKey::nil());
    storage.open(&crate::search::corpus::search_schema::search_schema()).unwrap();
    storage
}

#[test]
fn zut_rebuild_replaces_rows_and_writes_totals() {
    use persistence_kit::{Storage, TypedValue};
    let storage = memory_storage();
    let rows = storage.row_store();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired)).unwrap();
    let old = SearchMeta { delta_generation: 7, store_revision: Some(9), content_basis: true, ..SearchMeta::default() };
    let docs = [("n1", "a.ts", tokens("get user")), ("n2", "b.ts", tokens("set user name"))];
    let meta = write_base_tables(&storage, &docs, 4, old, &mut || {}).unwrap();
    let expected = SearchMeta { documents: 2, total_tokens: 5, base_generation: 4, delta_generation: 8, store_revision: None, content_basis: false };
    assert_eq!(meta, expected);
    assert_eq!(crate::search::corpus::read_search_meta::read_search_meta(rows.as_ref()).unwrap(), Some(expected));
    let found = rows.query("search_docs", None, &[], None, None).unwrap();
    assert_eq!(found.len(), 2);
    for (id, file, length) in [("n1", "a.ts", 2), ("n2", "b.ts", 3)] {
        let row = found.iter().find(|row| row.get("node_id") == Some(&TypedValue::Text(id.to_string()))).unwrap();
        assert_eq!(row.get("file_path"), Some(&TypedValue::Text(file.to_string())));
        assert_eq!(row.get("length"), Some(&TypedValue::Int(length)));
        assert_eq!(row.get("tier"), Some(&TypedValue::Int(0)));
    }
}

#[test]
fn zut_rebuild_failure_rolls_back_rows_and_meta() {
    use persistence_kit::{Storage, TypedValue};
    let storage = memory_storage();
    let rows = storage.row_store();
    rows.insert("search_docs", doc_row("stale", "x.ts", 3, DocTier::Retired)).unwrap();
    let old = SearchMeta { documents: 1, total_tokens: 3, base_generation: 2, delta_generation: 7, store_revision: Some(9), content_basis: true };
    crate::search::corpus::write_search_meta::write_search_meta(rows.as_ref(), &old).unwrap();
    let docs = [("duplicate", "a.ts", tokens("get user")), ("duplicate", "b.ts", tokens("set user name"))];
    let error = write_base_tables(&storage, &docs, 4, old, &mut || {}).unwrap_err();
    assert!(error.starts_with("search sidecar: rebuild: "), "{error}");
    let found = rows.query("search_docs", None, &[], None, None).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].get("node_id"), Some(&TypedValue::Text("stale".into())));
    assert_eq!(found[0].get("file_path"), Some(&TypedValue::Text("x.ts".into())));
    assert_eq!(found[0].get("length"), Some(&TypedValue::Int(3)));
    assert_eq!(found[0].get("tier"), Some(&TypedValue::Int(2)));
    assert_eq!(crate::search::corpus::read_search_meta::read_search_meta(rows.as_ref()).unwrap(), Some(old));
}
