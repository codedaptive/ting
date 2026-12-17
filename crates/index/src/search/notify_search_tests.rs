// codechi:test rit
use std::path::Path;

use super::notify_search::notify_search;
use super::search_test_support::store_with;
use super::RecordingSearchSink;
use ::search::search::SearchSink;
use super::SinkCall;
use ::shared::Node;

mod integration {
    use super::*;

    #[test]
    fn rit_a_batch_replaces_with_the_stored_nodes_then_removes_then_stamps_the_stores_content_revision_then_commits() {
        let (_dir, store) = store_with("notify-batch", &[("a.rs", "pub fn a() {}\n")]);
        let ids: Vec<String> = store.nodes_by_file("a.rs").unwrap().into_iter().map(|n| n.id).collect();
        let mut sink = RecordingSearchSink::default();
        let warning = notify_search(&store, &mut sink, &["a.rs".into()], &["gone.rs".into()], false);
        assert_eq!(warning, None);
        assert_eq!(
            sink.calls,
            vec![
                SinkCall::Begin,
                SinkCall::ReplaceFile { path: "a.rs".into(), node_ids: ids },
                SinkCall::RemoveFile { path: "gone.rs".into() },
                SinkCall::Stamp { revision: store.content_revision().unwrap() },
                SinkCall::Commit,
            ]
        );
    }

    #[test]
    fn with_no_file_only_a_due_stamp_is_sent() {
        let (_dir, store) = store_with("notify-nothing", &[]);
        let revision = store.content_revision().unwrap();
        // (row, stamp_due, the calls)
        let rows = [
            ("no stamp due: nothing is called", false, vec![]),
            ("the sync set its mark: begin, stamp, commit", true, vec![
                SinkCall::Begin,
                SinkCall::Stamp { revision },
                SinkCall::Commit,
            ]),
        ];
        for (row, stamp_due, calls) in rows {
            let mut sink = RecordingSearchSink::default();
            assert_eq!(notify_search(&store, &mut sink, &[], &[], stamp_due), None, "{row}");
            assert_eq!(sink.calls, calls, "{row}");
        }
    }

    #[test]
    fn the_first_failure_ends_the_batch_without_commit() {
        let (_dir, store) = store_with("notify-fails", &[("a.rs", "pub fn a() {}\n")]);
        let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
        let warning = notify_search(&store, &mut sink, &["a.rs".into()], &[], false).unwrap();
        assert!(warning.starts_with("search sidecar: begin failed"), "{warning}");
        assert_eq!(sink.calls, vec![SinkCall::Begin]);
    }

    #[test]
    fn rit_a_refused_stamp_ends_the_batch_without_commit() {
        let (_dir, store) = store_with("notify-stamp-refused", &[("a.rs", "pub fn a() {}\n")]);
        let mut sink = StampRefused::default();
        let warning = notify_search(&store, &mut sink, &[], &["a.rs".into()], false).unwrap();
        assert!(warning.starts_with("search sidecar: stamp failed"), "{warning}");
        assert_eq!(sink.0.calls.last(), Some(&SinkCall::RemoveFile { path: "a.rs".into() }));
    }
}

/// A recording sink that refuses only `stamp`.
#[derive(Default)]
struct StampRefused(RecordingSearchSink);

impl SearchSink for StampRefused {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        self.0.rebuild(nodes)
    }
    fn begin(&mut self) -> Result<(), String> {
        self.0.begin()
    }
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        self.0.replace_file(path, nodes)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        self.0.remove_file(path)
    }
    fn commit(&mut self) -> Result<(), String> {
        self.0.commit()
    }
    fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        self.0.discard(db_path)
    }
    fn stamp(&mut self, _revision: u64) -> Result<(), String> {
        Err("no stamp".to_string())
    }
}
