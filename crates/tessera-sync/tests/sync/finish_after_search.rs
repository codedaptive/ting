//! A build or whole-tree sync remains incomplete until search has received its rows and stamp.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use index_search::NoSearchSink;
use search_sink_fake::{RecordingSearchSink, SinkCall};
use ::search_sink_api::SearchSink;
use ::shared_model::Node;
use ::graph_data::IndexCompletion;
use ::store_handle::Store;

use crate::support::{temp_tree, write};

type Handshake = Arc<(Mutex<(bool, bool)>, Condvar)>;

struct BlockingSink {
    handshake: Handshake,
    calls: RecordingSearchSink,
}

impl SearchSink for BlockingSink {
    fn rebuild(&mut self, nodes: &[Node]) -> Result<(), String> { self.calls.rebuild(nodes) }
    fn begin(&mut self) -> Result<(), String> { self.calls.begin() }
    fn replace_file(&mut self, path: &str, nodes: &[Node]) -> Result<(), String> {
        self.calls.replace_file(path, nodes)
    }
    fn remove_file(&mut self, path: &str) -> Result<(), String> { self.calls.remove_file(path) }
    fn commit(&mut self) -> Result<(), String> { self.calls.commit() }
    fn discard(&mut self, path: &Path) -> Result<(), String> { self.calls.discard(path) }
    fn stamp(&mut self, revision: u64) -> Result<(), String> {
        let (state, signal) = &*self.handshake;
        let mut state = state.lock().unwrap();
        state.0 = true;
        signal.notify_one();
        let (state, _) = signal.wait_timeout_while(state, Duration::from_secs(30), |state| !state.1).unwrap();
        assert!(state.1, "observer did not release the stamp");
        self.calls.stamp(revision)
    }
}

// Release the job even if the observer's assertion fails.
struct Release(Handshake);

impl Drop for Release {
    fn drop(&mut self) {
        let (state, signal) = &*self.0;
        state.lock().unwrap().1 = true;
        signal.notify_one();
    }
}

fn observe_stamp<F>(db: &Path, job: F) -> RecordingSearchSink
where
    F: FnOnce(BlockingSink) -> RecordingSearchSink + Send,
{
    let handshake = Arc::new((Mutex::new((false, false)), Condvar::new()));
    std::thread::scope(|scope| {
        let sink = BlockingSink { handshake: Arc::clone(&handshake), calls: RecordingSearchSink::default() };
        let job = scope.spawn(move || job(sink));
        let release = Release(Arc::clone(&handshake));
        let (state, signal) = &*handshake;
        let (state, _) = signal
            .wait_timeout_while(state.lock().unwrap(), Duration::from_secs(30), |state| !state.0)
            .unwrap();
        assert!(state.0, "job did not reach its search stamp");
        drop(state);
        let reader = Store::open_reader(db).unwrap();
        assert_eq!(reader.completion().unwrap(), IndexCompletion::Incomplete, "job finished before its search stamp");
        drop(reader);
        drop(release);
        job.join().unwrap()
    })
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_a_cold_build_reads_incomplete_until_its_search_index_is_stamped", move || {
        let tree = temp_tree("finish-after-search-build");
        let root = tree.root.join("repo");
        let db = tree.root.join("index.db");
        write(&root, "src/a.rs", "pub fn alpha() {}\n");
        write(&root, "src/b.rs", "pub fn bravo() {}\n");
        let calls = observe_stamp(&db, |mut sink| {
            let store = Store::open_writer(&db).unwrap();
            let result = store.with_cold_build(|store| {
                index_repo(&root, store, &IndexOptions::default(), &mut sink, &mut |_| {}, None)
            }).unwrap();
            assert!(result.success && result.warnings.is_empty(), "{result:?}");
            sink.calls
        });
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert!(calls.calls.iter().any(|call| matches!(call, SinkCall::Rebuild { node_ids } if !node_ids.is_empty())));
        assert!(calls.calls.contains(&SinkCall::Stamp { revision: store.content_revision().unwrap() }));
    });

    cases.check("zit_a_whole_tree_sync_reads_incomplete_until_its_search_batch_is_stamped", move || {
        let tree = temp_tree("finish-after-search-sync");
        let root = tree.root.join("repo");
        let db = tree.root.join("index.db");
        write(&root, "src/a.rs", "pub fn alpha() {}\n");
        write(&root, "src/b.rs", "pub fn bravo() {}\n");
        let store = Store::open_writer(&db).unwrap();
        let result = store.with_cold_build(|store| {
            index_repo(&root, store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None)
        }).unwrap();
        assert!(result.success, "{result:?}");
        drop(store);
        write(&root, "src/a.rs", "pub fn alpha_edited() {}\n");
        let calls = observe_stamp(&db, |mut sink| {
            let store = Store::open_writer(&db).unwrap();
            let result = sync_repo(&root, &store, &IndexOptions::default(), &mut sink, &mut |_| {}, None).unwrap();
            assert!(result.success && result.warnings.is_empty(), "{result:?}");
            assert_eq!(result.modified, ["src/a.rs"]);
            sink.calls
        });
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert!(calls.calls.iter().any(|call| matches!(
            call,
            SinkCall::ReplaceFile { path, node_ids } if path == "src/a.rs" && !node_ids.is_empty()
        )));
        assert!(calls.calls.contains(&SinkCall::Stamp { revision: store.content_revision().unwrap() }));
    });
}

#[test]
fn blocking_sink_contract() {
    let mut sink = BlockingSink {
        handshake: Arc::new((Mutex::new((false, true)), Condvar::new())),
        calls: RecordingSearchSink::default(),
    };
    search_sink_api::contracts::check(&mut sink, Path::new("index.db"), false, false, &mut || {});
    assert!(sink.handshake.0.lock().unwrap().0);
}
