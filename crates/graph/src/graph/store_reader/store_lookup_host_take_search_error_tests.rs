// codechi:test rit
//! `StoreLookupHost::take_search_error`: the kept error, handed out once.

use ::search::search::rank::SearchOptions;

use super::store_lookup_host::StoreLookupHost;
use super::test_index::TestIndex;

#[test]
fn the_kept_error_is_taken_once_and_the_slot_is_free_again() {
    let index = TestIndex::new("host-take-error", &[], &[], &[]);
    let host = StoreLookupHost::open(&index.folder().join(::store::location::DATABASE_FILENAME), SearchOptions::default())
        .unwrap();
    assert!(host.take_search_error().is_none());
    host.keep_error("first".into());
    assert_eq!(host.take_search_error().as_deref(), Some("first"));
    assert!(host.take_search_error().is_none());
    host.keep_error("third".into());
    assert_eq!(host.take_search_error().as_deref(), Some("third"));
}
