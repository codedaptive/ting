// codechi:test zit
use super::status_tool_reads::status_tool_reads as read_status;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use server_core::anchor::{select_index_root_for_call_fenced, FencedSelection};
use server_core::projects::{open_fake_project, OpenProjects};
use server_core::protocol::{LayerState, QueuePlace, ToolRegistry};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

struct Builder {
    gate: (Mutex<bool>, Condvar),
    asked: AtomicUsize,
}

impl Builder {
    fn wait(&self) {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let (lock, ready) = &self.gate;
        drop(ready.wait_while(lock.lock().unwrap(), |open| !*open).unwrap());
    }

    fn open(&self) {
        let (lock, ready) = &self.gate;
        *lock.lock().unwrap() = true;
        ready.notify_all();
    }
}

impl ProjectBuilder for Builder {
    fn layer_state_by(&self, _: &Path, _: Option<&str>, _: Instant) -> Option<LayerState> {
        self.wait();
        Some(LayerState::Running)
    }

    fn queue_place_by(&self, _: &Path, _: Option<&str>, _: Instant) -> Option<QueuePlace> {
        self.wait();
        None
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

fn builder(open: bool) -> Arc<Builder> {
    Arc::new(Builder {
        gate: (Mutex::new(open), Condvar::new()),
        asked: AtomicUsize::new(0),
    })
}

fn engine_with(builder: Option<&Arc<Builder>>) -> Engine {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    match builder {
        Some(builder) => engine.with_builder(builder.clone()),
        None => engine,
    }
}

fn real_select(path: &Path, fenced: &dyn Fn(&Path) -> bool) -> FencedSelection {
    select_index_root_for_call_fenced(path, false, fenced)
}

fn initialized_index(root: &Path) {
    let db = ::store::location::database_path(root);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let store = ::store::Store::open_writer(&db).unwrap();
    store.finish_index_job(&Default::default(), &[], 1).unwrap();
    store.close().unwrap();
}

#[test]
fn status_tool_reads() {
    let project = Path::new("/status-tool-reads/absent");
    let selected = Path::new("/status-tool-reads/root");
    for (row, open, bound, select, layer, late, index_root) in [
        ("no builder", None, Duration::from_secs(60), Some(selected), None, vec![], selected),
        ("answers at once", Some(true), Duration::from_secs(60), Some(selected), Some(LayerState::Running), vec![], selected),
        ("blocks", Some(false), Duration::ZERO, Some(selected), None, vec!["layerBuild", "indexSync"], selected),
        ("no root selected", None, Duration::from_secs(60), None, None, vec![], project),
    ] {
        let builder = open.map(builder);
        let engine = engine_with(builder.as_ref());
        let reads = read_status(&engine, project, Instant::now(), bound, &|_: &Path, _: &dyn Fn(&Path) -> bool| {
            FencedSelection::Selected(select.map(Path::to_path_buf))
        });
        if let Some(builder) = &builder {
            builder.open();
        }
        assert_eq!(reads.layer_state, layer, "{row}");
        assert_eq!(reads.queue_place, None, "{row}");
        assert_eq!(reads.not_read_in_time, late, "{row}");
        assert!(!reads.rebuilding_or_removing, "{row}");
        assert_eq!(reads.index_root, index_root, "{row}");
    }
}

#[test]
fn status_tool_reads_under_a_fenced_root() {
    for (row, index, call, rebuilding, index_root) in [
        ("no index between", None, "outer/a/b", true, "outer"),
        ("the fenced root holds an index", Some("outer"), "outer/a", true, "outer"),
        ("a nested folder's own index", Some("outer/inner"), "outer/inner/src", false, "outer/inner"),
    ] {
        let tmp = ::shared::test_repo::TempDir::new("status-tool-reads-fenced");
        std::fs::create_dir_all(tmp.join(call)).unwrap();
        if let Some(index) = index {
            initialized_index(&tmp.join(index));
        }
        let builder = builder(true);
        let engine = engine_with(Some(&builder));
        let project = tmp.join(call);
        let reads = engine.projects.release_fenced_in(&tmp.join("outer"), None, || {
            read_status(&engine, &project, Instant::now(), Duration::from_secs(60), &real_select)
        });
        if rebuilding {
            assert_eq!(builder.asked.load(Ordering::SeqCst), 0, "{row}");
            assert_eq!(reads.layer_state, None, "{row}");
            assert_eq!(reads.queue_place, None, "{row}");
            assert_eq!(reads.not_read_in_time, Vec::<&str>::new(), "{row}");
        }
        assert_eq!(reads.rebuilding_or_removing, rebuilding, "{row}");
        assert_eq!(reads.index_root, tmp.join(index_root), "{row}");
    }
}

#[cfg(unix)]
#[test]
fn status_tool_reads_sees_a_fence_through_a_symlink() {
    let tmp = ::shared::test_repo::TempDir::new("status-tool-reads-symlink");
    std::fs::create_dir_all(tmp.join("x/y")).unwrap();
    std::fs::create_dir_all(tmp.join("a")).unwrap();
    std::os::unix::fs::symlink(tmp.join("x/y"), tmp.join("a/link")).unwrap();
    let fence = std::fs::canonicalize(tmp.join("x")).unwrap();
    let project = tmp.join("a/link/b");
    let builder = builder(false);
    let engine = engine_with(Some(&builder));
    let reads = engine.projects.release_fenced_in(&fence, None, || {
        read_status(&engine, &project, Instant::now(), Duration::from_secs(60), &real_select)
    });
    assert_eq!(builder.asked.load(Ordering::SeqCst), 0);
    builder.open();
    assert!(reads.rebuilding_or_removing);
    assert_eq!(reads.layer_state, None);
    assert_eq!(reads.queue_place, None);
    assert_eq!(reads.not_read_in_time, Vec::<&str>::new());
    assert_eq!(reads.index_root, fence);
}
