use index_search::{check_search, notify_search, RecordingSearchSink, SinkCall};
use shared::test_support::TempDir;
use store::Store;

#[test]
fn only_an_existing_sidecar_stamped_with_the_content_revision_is_kept() {
    let dir = TempDir::new("stamps");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let content = store.content_revision().unwrap();
    for (stamp, created, rebuild) in [
        (None, false, true),
        (Some(content + 1), false, true),
        (Some(content), true, true),
        (Some(content), false, false),
    ] {
        let mut sink = RecordingSearchSink { stamp, ..Default::default() };
        assert_eq!(check_search(&store, &mut sink, created), None);
        assert_eq!(sink.calls.iter().any(|c| matches!(c, SinkCall::Rebuild { .. })), rebuild);
        assert_eq!(sink.stamp, Some(content));
        sink.calls.clear();
        assert_eq!(check_search(&store, &mut sink, false), None);
        assert!(sink.calls.is_empty());
    }
}

#[test]
fn the_first_failure_ends_the_batch_without_commit() {
    let dir = TempDir::new("notify");
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = notify_search(&store, &mut sink, &["a.rs".into()], &[], false).unwrap();
    assert!(warning.starts_with("search sidecar: begin failed"), "{warning}");
    assert_eq!(sink.calls, vec![SinkCall::Begin]);
}
