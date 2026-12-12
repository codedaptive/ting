// codechi:test rit
use super::search_test_support::store_with;
use super::stamp_search::stamp_search;
use super::{RecordingSearchSink, SinkCall};
use ::search::search::SearchSink;

#[test]
fn rit_the_stores_content_revision_after_its_commits_is_stamped() {
    let (_dir, store) = store_with("stamp-search", &[("a.rs", "pub fn a() {}\n")]);
    let revision = store.content_revision().unwrap();
    assert_ne!(revision, 0, "the store has committed index rows");
    let mut sink = RecordingSearchSink::default();
    assert_eq!(stamp_search(&store, &mut sink), None);
    assert_eq!(sink.calls, vec![SinkCall::Stamp { revision }]);
    assert_eq!(sink.stamped_content_revision(), Ok(Some(revision)));
}

#[test]
fn rit_a_refused_stamp_is_a_warning() {
    let (_dir, store) = store_with("stamp-search-refused", &[]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = stamp_search(&store, &mut sink).unwrap();
    assert!(warning.starts_with("search sidecar: stamp failed"), "{warning}");
}

// The branch where `Store::content_revision` itself fails is not driven here: the store gives no way to make that one
// primary-key read fail on an open store short of writing bad bytes into its file. The store's own
// `read_counter_tests` cover the read's error (a stored value that is not a count).
