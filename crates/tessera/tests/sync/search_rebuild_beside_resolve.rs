// codechi:test rit
//! A full build rebuilds search alongside resolution and stamps the store content revision.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use ::index::{index_repo, store_nodes, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, RecordingSearchSink, SinkCall};
use ::search::SearchSink;
use ::shared::{EdgeKind, Node};
use ::store::Store;

use crate::support::{temp_tree, write};

struct NotifyingSink {
    handshake: Arc<(Mutex<(bool, bool)>, Condvar)>,
    saw_release: bool,
    calls: RecordingSearchSink,
}

impl SearchSink for NotifyingSink {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> {
        let (state, signal) = &*self.handshake;
        let mut state = state.lock().unwrap();
        state.0 = true;
        signal.notify_one();
        let (state, _) = signal.wait_timeout_while(state, Duration::from_secs(30), |state| !state.1).unwrap();
        self.saw_release = state.1;
        drop(state);
        self.calls.rebuild(nodes)
    }

    fn begin(&mut self) -> Result<(), String> {
        self.calls.begin()
    }

    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        self.calls.replace_file(path, nodes)
    }

    fn remove_file(&mut self, path: &str) -> Result<(), String> {
        self.calls.remove_file(path)
    }

    fn commit(&mut self) -> Result<(), String> {
        self.calls.commit()
    }

    fn discard(&mut self, path: &Path) -> Result<(), String> {
        self.calls.discard(path)
    }

    fn stamp_content_revision(&mut self, revision: u64) -> Result<(), String> {
        self.calls.stamp_content_revision(revision)
    }
}

struct SinkProgressWaiter {
    progress: Arc<(Mutex<Vec<IndexProgress>>, Condvar)>,
    every_wait_met: bool,
    calls: RecordingSearchSink,
}

impl SearchSink for SinkProgressWaiter {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> { self.calls.rebuild(nodes) }

    fn rebuild_with_progress(&mut self, nodes: &[Node], progress: &mut dyn FnMut()) -> Result<(), String> {
        self.every_wait_met = true;
        let (log, signal) = &*self.progress;
        for _ in 0..4 {
            let before = log.lock().unwrap().iter()
                .filter(|report| report.total == 0 && report.phase != IndexPhase::Scanning).count();
            progress();
            let (log, _) = signal.wait_timeout_while(log.lock().unwrap(), Duration::from_secs(30), |log| {
                log.iter().filter(|report| report.total == 0 && report.phase != IndexPhase::Scanning).count() <= before
            }).unwrap();
            if log.iter().filter(|report| report.total == 0 && report.phase != IndexPhase::Scanning).count() <= before {
                self.every_wait_met = false;
                break;
            }
        }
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

fn repository(root: &Path) {
    write(root, "src/lib.rs", "mod greet;\nmod helper;\n");
    write(root, "src/greet.rs", "use crate::helper::helper;\npub fn greet() { helper(); }\n");
    write(root, "src/helper.rs", "pub fn helper() {}\npub fn removed() {}\n");
}

fn assert_rebuild_calls(store: &Store, calls: &[SinkCall]) {
    let [SinkCall::Rebuild { node_ids }, SinkCall::Begin, SinkCall::Stamp { revision }, SinkCall::Commit] = calls else {
        panic!("unexpected search calls: {calls:?}");
    };
    assert_eq!(*revision, store.content_revision().unwrap());
    let mut expected: Vec<_> = store_nodes(store).unwrap().into_iter().map(|node| node.id).collect();
    let mut actual = node_ids.clone();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_eq!(actual, expected);
}

fn assert_outcome(store: &Store, calls: &[SinkCall]) {
    assert_rebuild_calls(store, calls);
    let greet = &store.nodes_by_name("greet").unwrap()[0];
    let helper = &store.nodes_by_name("helper").unwrap()[0];
    assert!(store.edges_out(&greet.id, &[EdgeKind::Calls]).unwrap().iter().any(|edge| edge.target == helper.id));
}

#[test]
fn zit_rebuild_enters_during_resolution() {
    let tree = temp_tree("search-rebuild-overlap");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let handshake = Arc::new((Mutex::new((false, false)), Condvar::new()));
    let mut sink = NotifyingSink {
        handshake: Arc::clone(&handshake),
        saw_release: false,
        calls: RecordingSearchSink::default(),
    };
    let mut saw_rebuild = None;
    let result = index_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |progress| {
        if progress.phase == IndexPhase::Resolving && saw_rebuild.is_none() {
            let (state, signal) = &*handshake;
            let (mut state, _) = signal.wait_timeout_while(state.lock().unwrap(), Duration::from_secs(30), |state| !state.0).unwrap();
            saw_rebuild = Some(state.0);
            state.1 = true;
            signal.notify_one();
        }
    }, None).unwrap();

    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_outcome(&store, &sink.calls.calls);
    assert_eq!(saw_rebuild, Some(true), "rebuild did not enter during resolution");
    assert!(sink.saw_release, "rebuild did not observe the resolution callback");
}

#[test]
fn zit_search_rebuild_beside_resolve_forwards_sink_progress() {
    let tree = temp_tree("search-rebuild-sink-progress");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let progress = Arc::new((Mutex::new(Vec::new()), Condvar::new()));
    let mut sink = SinkProgressWaiter {
        progress: Arc::clone(&progress),
        every_wait_met: false,
        calls: RecordingSearchSink::default(),
    };
    let options = IndexOptions { resolve: false, ..IndexOptions::default() };
    let result = index_repo(&root, &store, &options, &mut sink, &mut |report| {
        let (log, signal) = &*progress;
        log.lock().unwrap().push(report.clone());
        signal.notify_one();
    }, None).unwrap();

    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_rebuild_calls(&store, &sink.calls.calls);
    assert!(sink.every_wait_met, "sink progress did not reach the index callback");
    let log = progress.0.lock().unwrap();
    let last_real = log.iter().rev().find(|report| report.total > 0 || report.phase == IndexPhase::Scanning);
    assert_eq!(last_real.map(|report| report.phase), Some(IndexPhase::Storing), "progress: {log:?}");
    let mut last_phase = None;
    for report in log.iter() {
        if report.total == 0 && report.phase != IndexPhase::Scanning {
            assert_eq!(Some(report.phase), last_phase, "a pulse repeats the shown phase; progress: {log:?}");
            assert_eq!(report.current, 0);
            assert_eq!(report.current_file, None);
        } else {
            last_phase = Some(report.phase);
        }
    }
}

fn serial_outcome(existing: bool) {
    let tree = temp_tree("search-rebuild-outcome");
    let root = tree.root.join("repo");
    repository(&root);
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let options = IndexOptions::default();
    if existing {
        let first = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(first.success && first.warnings.is_empty(), "{first:?}");
        write(&root, "src/helper.rs", "pub fn helper() {}\n");
    }
    let mut sink = RecordingSearchSink::default();
    let result = index_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success && result.warnings.is_empty(), "{result:?}");
    assert_outcome(&store, &sink.calls);
}

macro_rules! outcome_cases {
    ($($name:ident: $existing:expr),+ $(,)?) => {
        $(#[test] fn $name() { serial_outcome($existing); })+
    };
}

outcome_cases! {
    zit_rebuild_matches_serial_on_fresh_store: false,
    zit_rebuild_matches_serial_after_edit_on_existing_store: true,
}
