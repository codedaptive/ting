//! A full build rebuilds search alongside resolution and stamps the store content revision.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use ::index_build::index_repo;
use {index_search::{store_nodes, NoSearchSink}, search_sink_fake::{RecordingSearchSink, SinkCall}};
use {index_types::IndexOptions, index_data::{IndexPhase, IndexProgress}};
use ::search_sink_api::SearchSink;
use ::shared_model::{EdgeKind, Node};
use ::store_handle::Store;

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

    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        self.calls.stamp(revision)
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
    fn stamp(&mut self, revision: u64) -> Result<(), String> { self.calls.stamp(revision) }
}

fn repository(root: &Path) {
    write(root, "src/lib.rs", "mod greet;\nmod helper;\n");
    write(root, "src/greet.rs", "use crate::helper::helper;\npub fn greet() { helper(); }\n");
    write(root, "src/helper.rs", "pub fn helper() {}\npub fn removed() {}\n");
}

fn assert_outcome(store: &Store, calls: &[SinkCall]) {
    let node_ids = store_nodes(store).unwrap().into_iter().map(|node| node.id).collect();
    assert_eq!(calls, [
        SinkCall::Rebuild { node_ids },
        SinkCall::Begin,
        SinkCall::Stamp { revision: store.content_revision().unwrap() },
        SinkCall::Commit,
    ]);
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

mod serial;
use serial::*;
mod progress;
mod contracts;

pub(crate) fn cases(cases: &mut crate::Cases) {
    progress::cases(cases);
}
