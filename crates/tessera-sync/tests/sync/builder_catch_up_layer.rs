//! Catch-up requests against held overlay layers, through the client and the service wire.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use ::builder_registry::{register_project_over, RegisterOptions};
use index_data::ProjectKind;
use ::builder_layers::read_layer_currency;
use ::builder_protocol::{CatchUpOutcome, EnsureOutcome};
use ::index_overlay::{build_overlay, OverlayCurrency, OVERLAY_BUILD_KEY};
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ccvcslib::{GitVcs, Revision};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path};
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use serde_json::json;

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH};
use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

struct Fixture {
    tree: TempTree,
    state: PathBuf,
    layer: PathBuf,
    base: Store,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let base_root = tree.root.join("base");
        write(&base_root, "a.rs", "pub fn a() {}\n");
        git(&base_root, &["init", "-q"]);
        write(&base_root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        git(&base_root, &["add", "."]);
        git(&base_root, &["commit", "-q", "-m", "base"]);
        let commit = git(&base_root, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
        let base = Store::open_writer(&database_path(&base_root)).unwrap();
        assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let layer = tree.root.join("worktree");
        git(&base_root, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
        let state = tree.root.join("state");
        register_project_over(&state, &layer, &RegisterOptions {
            base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
        }, &vcs).unwrap();
        let reader = Box::new(Store::open_reader(base.path()).unwrap());
        let overlay = LayeredStore::create(&database_path(&layer), reader).unwrap();
        let (_, result) = build_overlay(overlay, base.content_revision().unwrap(), &vcs, &layer,
            &Revision(commit), &options, &mut |_| {}, None).unwrap();
        assert!(result.success);
        Self { tree, state, layer, base }
    }

    fn mark(&self) {
        let reader = Box::new(Store::open_reader(self.base.path()).unwrap());
        let layer = LayeredStore::open(&database_path(&self.layer), reader).unwrap().into_store();
        layer.set_metadata(OVERLAY_BUILD_KEY, "1", 1_000).unwrap();
        drop(layer);
        assert_eq!(read_layer_currency(&self.state, &self.layer).unwrap(), Some(OverlayCurrency::Marked));
    }
}

struct EnqueueClock {
    armed: AtomicBool,
    entered: mpsc::Sender<()>,
}
impl ::builder_queue::QueueClock for EnqueueClock {
    fn now_ms(&self) -> u64 {
        if self.armed.swap(false, Ordering::SeqCst) {
            let _ = self.entered.send(());
        }
        ::builder_queue::QueueClock::now_ms(&::builder_queue::SystemClock)
    }
}

#[test]
fn zit_catch_up_layer_outlasts_a_held_writer_lock_with_timed_out_and_a_later_call_answers_caught_up() {
    struct HeldRebuild {
        child: std::process::Child,
        path: PathBuf,
    }
    impl Drop for HeldRebuild {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
            let _ = std::fs::remove_file(&self.path);
        }
    }

    let f = Fixture::new("catch-up-layer-lock");
    let root = f.layer.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process_with(&f.state, |options| {
        let watch_options = options.watch_options.clone();
        options.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
    });
    let ensured = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    f.mark();
    let end = format!(" job end catch-up {root} ok");
    let previous_ends = jobs.all().iter().filter(|line| line.ends_with(&end)).count();
    let held = HeldRebuild {
        child: std::process::Command::new("sleep").arg("600").spawn().unwrap(),
        path: ::host_lock::writer::writer_pid_path(&f.layer, ::host_lock::writer::REBUILD_LOCK_FILE),
    };
    std::fs::write(&held.path, json!({"pid": held.child.id(), "mode": "rebuild"}).to_string()).unwrap();
    let timed_out = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 500}));
    assert_eq!(timed_out["ok"], true, "{timed_out}");
    assert_eq!(timed_out["result"], json!({"kind": "timedOut"}), "{timed_out}");
    drop(held);
    assert!(jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&end)).count() > previous_ends), "{:?}", jobs.all());
    let caught_up = wire.request("catchUpLayer", json!({"root": root, "timeoutMs": 600_000}));
    assert_eq!(caught_up["ok"], true, "{caught_up}");
    assert_eq!(caught_up["result"], json!({"kind": "caughtUp"}), "{caught_up}");
    assert_eq!(read_layer_currency(&f.state, &f.layer).unwrap(), Some(OverlayCurrency::Current));
    wire.close();
    serving.join().unwrap();
}

mod waiting;
mod interruption;
mod failure;

pub(crate) fn cases(cases: &mut crate::Cases) {
    waiting::cases(cases);
    interruption::cases(cases);
    failure::cases(cases);
}
