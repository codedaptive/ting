// codechi:test rit
use super::rebuild_search::rebuild_search;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

#[test]
fn rit_every_stored_node_goes_to_one_rebuild_file_by_file_then_the_stores_content_revision_is_stamped() {
    let files = [("b.rs", "pub fn b() {}\n"), ("a.rs", "pub fn a() {}\npub fn c() {}\n")];
    let (_dir, store) = store_with("rebuild-all", &files);
    let mut expected: Vec<String> = Vec::new();
    for path in ["a.rs", "b.rs"] {
        expected.extend(store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id));
    }
    assert!(expected.len() >= 3, "{expected:?}");
    let mut sink = RecordingSearchSink::default();
    assert_eq!(rebuild_search(&store, &mut sink), None);
    let revision = store.content_revision().unwrap();
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Rebuild { node_ids: expected },
            SinkCall::Begin,
            SinkCall::Stamp { revision },
            SinkCall::Commit,
        ]
    );
    assert_eq!(sink.stamp, Some(revision));
}

#[test]
fn rit_a_refused_rebuild_is_a_warning_and_nothing_is_stamped() {
    let (_dir, store) = store_with("rebuild-refused", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = rebuild_search(&store, &mut sink).unwrap();
    assert!(warning.starts_with("search sidecar: rebuild failed"), "{warning}");
    assert_eq!(sink.calls.len(), 1);
}
