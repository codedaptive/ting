// codechi:test rit
use super::rebuild_search_nodes::rebuild_search_nodes;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

mod integration {
    use super::*;
    use std::cell::Cell;
    use std::path::Path;
    use std::rc::Rc;
    use ::search::SearchSink;
    use ::shared::Node;

    struct ProgressSink {
        on_file_count: Rc<Cell<usize>>,
        count_at_entry: Option<usize>,
        calls: RecordingSearchSink,
    }

    impl SearchSink for ProgressSink {
        fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> { self.calls.rebuild(nodes) }
        fn rebuild_with_progress(&mut self, nodes: &[Node], progress: &mut dyn FnMut()) -> Result<(), String> {
            self.count_at_entry = Some(self.on_file_count.get());
            for _ in 0..3 { progress(); }
            self.calls.rebuild(nodes)
        }
        fn begin(&mut self) -> Result<(), String> { self.calls.begin() }
        fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> { self.calls.replace_file(path, nodes) }
        fn remove_file(&mut self, path: &str) -> Result<(), String> { self.calls.remove_file(path) }
        fn commit(&mut self) -> Result<(), String> { self.calls.commit() }
        fn discard(&mut self, path: &Path) -> Result<(), String> { self.calls.discard(path) }
    }

    #[test]
    fn zit_rebuild_search_nodes_forwards_sink_progress_after_file_reads() {
        let files = [("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")];
        let (_dir, store) = store_with("rebuild-nodes-progress", &files);
        let count = Rc::new(Cell::new(0));
        let mut sink = ProgressSink {
            on_file_count: Rc::clone(&count),
            count_at_entry: None,
            calls: RecordingSearchSink::default(),
        };
        let warning = rebuild_search_nodes(&store, &mut sink, &mut || count.set(count.get() + 1));
        assert_eq!(warning, None);
        assert_eq!(count.get(), 5);
        assert_eq!(sink.count_at_entry, Some(2));
    }

    #[test]
    fn zit_rebuild_search_nodes_hands_every_node_to_one_rebuild_and_stamps_nothing() {
        let files = [("b.rs", "pub fn b() {}\n"), ("a.rs", "pub fn a() {}\npub fn c() {}\n")];
        let (_dir, store) = store_with("rebuild-nodes", &files);
        let mut expected: Vec<String> = Vec::new();
        for path in ["a.rs", "b.rs"] {
            expected.extend(store.nodes_by_file(path).unwrap().into_iter().map(|n| n.id));
        }
        assert!(expected.len() >= 3, "{expected:?}");
        let rows: [(&str, bool); 2] = [("took", false), ("refused", true)];
        for (row, failing) in rows {
            let mut sink = RecordingSearchSink { failing, ..RecordingSearchSink::default() };
            let warning = rebuild_search_nodes(&store, &mut sink, &mut || {});
            assert_eq!(sink.calls, vec![SinkCall::Rebuild { node_ids: expected.clone() }], "{row}");
            match failing {
                false => assert_eq!(warning, None, "{row}"),
                true => {
                    let warning = warning.unwrap_or_default();
                    assert!(warning.starts_with("search sidecar: rebuild failed"), "{row}: {warning}");
                }
            }
        }
    }
}
