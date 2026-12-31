// codechi:test rit
use super::search_test_support::store_with;
use super::stamp_batch::stamp_batch;
use super::{RecordingSearchSink, SinkCall};

#[test]
fn rit_the_stores_content_revision_is_stamped_in_a_batch_of_its_own() {
    let (_dir, store) = store_with("stamp-batch", &[("a.rs", "pub fn a() {}\n")]);
    let revision = store.content_revision().unwrap();
    let mut sink = RecordingSearchSink::default();
    assert_eq!(stamp_batch(&store, &mut sink), None);
    assert_eq!(sink.calls, vec![SinkCall::Begin, SinkCall::Stamp { revision }, SinkCall::Commit]);
    assert_eq!(sink.stamp, Some(revision));
}

#[test]
fn a_refused_begin_is_a_warning_and_nothing_is_stamped() {
    let (_dir, store) = store_with("stamp-batch-refused", &[]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = stamp_batch(&store, &mut sink).unwrap();
    assert!(warning.starts_with("search sidecar: begin failed"), "{warning}");
    assert_eq!(sink.calls, vec![SinkCall::Begin]);
}
