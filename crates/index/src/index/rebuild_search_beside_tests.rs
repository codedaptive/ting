// codechi:test rit
use std::cell::Cell;
use std::collections::HashMap;

use super::index_test_support::{store_in, write};
use super::rebuild_search_beside::rebuild_search_beside;
use super::{extract_one, write_bundles, IndexPhase, IndexProgress};
use crate::{RecordingSearchSink, SinkCall};

mod integration {
    use super::*;
    use std::path::Path;
    use std::sync::mpsc;
    use std::time::Duration;
    use ::search::SearchSink;
    use ::shared::Node;

    /// Reports sidecar progress three times, then signals `entered`, then records the rebuild in `calls`.
    struct EnteringSink {
        entered: mpsc::Sender<()>,
        calls: RecordingSearchSink,
    }

    impl SearchSink for EnteringSink {
        fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> { self.calls.rebuild(nodes) }
        fn rebuild_with_progress(&mut self, nodes: &[Node], progress: &mut dyn FnMut()) -> Result<(), String> {
            for _ in 0..3 { progress(); }
            let _ = self.entered.send(());
            self.calls.rebuild(nodes)
        }
        fn begin(&mut self) -> Result<(), String> { self.calls.begin() }
        fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> { self.calls.replace_file(path, nodes) }
        fn remove_file(&mut self, path: &str) -> Result<(), String> { self.calls.remove_file(path) }
        fn commit(&mut self) -> Result<(), String> { self.calls.commit() }
        fn discard(&mut self, path: &Path) -> Result<(), String> { self.calls.discard(path) }
        fn stamp_content_revision(&mut self, revision: u64) -> Result<(), String> {
            self.calls.stamp_content_revision(revision)
        }
    }

    #[test]
    fn zit_rebuild_search_beside_returns_the_value_stamps_after_during_and_pulses_the_shown_phase() {
        let (dir, store) = store_in("rebuild-search-beside");
        let root = dir.join("project");
        let mut node_ids: Vec<String> = Vec::new();
        for (path, body) in [("a.rs", "pub fn a() {}\npub fn c() {}\n"), ("b.rs", "pub fn b() {}\n")] {
            write(&root, path, body);
            write_bundles(&store, &[extract_one(&root, path, &HashMap::new(), 7, &[])]).unwrap();
            node_ids.extend(store.nodes_by_file(path).unwrap().into_iter().map(|node| node.id));
        }
        assert!(node_ids.len() >= 3, "{node_ids:?}");
        // during writes this file's rows and deletes them again: two content-changing commits, and the store it
        // leaves holds the same two files for the next row's read.
        write(&root, "d.rs", "pub fn d() {}\n");
        let resolving = IndexProgress { phase: IndexPhase::Resolving, current: 1, total: 1, current_file: None };
        let pulse = IndexProgress { phase: IndexPhase::Storing, current: 0, total: 0, current_file: None };
        // (row, failing sink, the phase shown before the call, the reports expected): one pulse per file read (two
        // files), during's report, then one pulse for the sidecar's three reports, queued by the time during returns.
        let rows: [(&str, bool, Option<IndexPhase>, Vec<IndexProgress>); 3] = [
            ("took", false, None, vec![resolving.clone()]),
            ("refused", true, None, vec![resolving.clone()]),
            ("pulses", false, Some(IndexPhase::Storing), vec![pulse.clone(), pulse.clone(), resolving.clone(), pulse]),
        ];
        for (row, failing, shown, expected) in rows {
            let before = store.content_revision().unwrap();
            let (entered, entering) = mpsc::channel();
            let calls = RecordingSearchSink { failing, ..RecordingSearchSink::default() };
            let mut sink = EnteringSink { entered, calls };
            let mut reports: Vec<IndexProgress> = Vec::new();
            let phase = Cell::new(shown);
            let during = |progress: &mut dyn FnMut(&IndexProgress)| {
                let beside = entering.recv_timeout(Duration::from_secs(10));
                progress(&resolving);
                let written = write_bundles(&store, &[extract_one(&root, "d.rs", &HashMap::new(), 7, &[])]);
                (beside, written.and_then(|_| store.delete_file_rows("d.rs")).map(|_| 42))
            };
            let ((beside, value), warning) =
                rebuild_search_beside(&store, &mut sink, &mut |report| reports.push(report.clone()), &phase, during);
            assert_eq!(beside, Ok(()), "{row}: the rebuild runs while during runs");
            assert_eq!(value.ok(), Some(42), "{row}");
            let after = store.content_revision().unwrap();
            assert_ne!(after, before, "{row}: during's writes move the content revision");
            assert_eq!(reports, expected, "{row}");
            let rebuild = SinkCall::Rebuild { node_ids: node_ids.clone() };
            match failing {
                false => {
                    assert_eq!(warning, None, "{row}");
                    let stamp = SinkCall::Stamp { revision: after };
                    assert_eq!(sink.calls.calls, vec![rebuild, SinkCall::Begin, stamp, SinkCall::Commit], "{row}");
                }
                true => {
                    let warning = warning.unwrap_or_default();
                    assert!(warning.starts_with("search sidecar: rebuild failed"), "{row}: {warning}");
                    assert_eq!(sink.calls.calls, vec![rebuild], "{row}");
                }
            }
        }
    }
}
