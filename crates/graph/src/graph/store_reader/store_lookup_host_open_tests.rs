// codechi:test rit
//! `StoreLookupHost::open`: a host over an existing index; no index is the store's error.

use ::store::StoreError;
use ::search::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn rit_opens_over_an_index_with_nothing_loaded_yet() {
    let index = TestIndex::new("host-open", &[], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join(::store::location::DATABASE_FILENAME), SearchOptions::default())
        .unwrap();
    let state = host.search.lock().unwrap();
    assert!(state.1.is_none());
}

#[test]
fn rit_a_missing_index_is_no_index() {
    let index = TestIndex::new("host-open-missing", &[], &[], &[]);
    let opened = StoreLookupHost::open(&index.folder().join("absent.db"), SearchOptions::default());
    assert!(matches!(opened, Err(StoreError::NoIndex { .. })));
}
