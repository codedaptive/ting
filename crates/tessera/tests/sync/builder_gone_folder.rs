// codechi:test zit
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use ::builder::registry::{project_layer_of, register_project_over, registered_project_of, ProjectKind, RegisterOptions};
use ::builder::{QueueClock, SystemClock};
use ::index::overlay::build_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::{GitVcs, Revision};
use ::store::{location::database_path, LayeredStore, Store};
use serde_json::json;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::builder_teardown_support::{guarded, Fixture};
use crate::support::git;

struct EnqueueClock {
    armed: AtomicBool,
    entered: mpsc::Sender<()>,
}

impl QueueClock for EnqueueClock {
    fn now_ms(&self) -> u64 {
        let caller = std::thread::current().name()
            .is_none_or(|name| name == "tessera-builder-request" || !name.starts_with("tessera-builder-"));
        if caller && self.armed.swap(false, Ordering::SeqCst) {
            let _ = self.entered.send(());
        }
        SystemClock.now_ms()
    }
}

fn gone_during_catch_up(queued: bool, removed: bool) {
    guarded(move || {
        let f = Fixture::new(if queued { "gone-queued" } else { "gone-running" });
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, resolve: false, git: Some(&vcs), ..Default::default() };
        let base = Store::open_writer(&database_path(&f.main)).unwrap();
        assert!(index_repo(&f.main, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let commit = git(&f.main, &["rev-parse", "HEAD"]);
        let register = |root: &std::path::Path| register_project_over(&f.state, root, &RegisterOptions {
            base: Some(f.main.to_string_lossy().into_owned()), kind: Some(ProjectKind::Overlay), ..Default::default()
        }, &vcs).unwrap();
        register(&f.root);
        let overlay = LayeredStore::create(&database_path(&f.root), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (_, built) = build_overlay(overlay, base.content_revision().unwrap(), &vcs, &f.root,
            &Revision(commit), &options, &mut |_| {}, None).unwrap();
        assert!(built.success);
        drop(base);
        let sibling = f.tree.root.join("sibling");
        let root = f.root.to_str().unwrap().to_owned();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let release_rx = Mutex::new(release_rx);
        let gate = Arc::new(AtomicBool::new(false));
        let (enqueued_tx, enqueued_rx) = mpsc::channel();
        let clock = Arc::new(EnqueueClock { armed: AtomicBool::new(false), entered: enqueued_tx });
        let (mut wire, jobs, serving) = in_process_with(&f.state, |service| {
            service.clock = clock.clone();
            let gate = gate.clone();
            service.env = Arc::new(move |name| {
                if name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE" && gate.swap(false, Ordering::SeqCst) {
                    let _ = entered_tx.send(());
                    let _ = release_rx.lock().unwrap().recv();
                }
                None
            });
            let watch_options = service.watch_options.clone();
            service.watch_options = Arc::new(move || {
                let mut options = watch_options();
                options.watch.probe.env.get_or_insert_with(Default::default).insert("CCTING_NO_WATCH".into(), "1".into());
                options
            });
        });
        let ensured = wire.request("ensure", json!({"projectPath": root}));
        assert_eq!(ensured["result"]["kind"], "ready", "{ensured}");
        assert!(jobs.wait_ended_ok("catch-up", &root), "{:?}", jobs.all());
        if queued {
            git(&f.main, &["worktree", "add", "-q", "--detach", "../sibling", "HEAD"]);
            register(&sibling);
        }
        let starts = format!(" job start catch-up {root}");
        let previous_starts = jobs.all().iter().filter(|line| line.ends_with(&starts)).count();
        gate.store(true, Ordering::SeqCst);
        if queued {
            let sibling_reply = wire.request("ensure", json!({"projectPath": sibling}));
            assert_eq!(sibling_reply["result"]["kind"], "building", "{sibling_reply}");
            entered_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
            clock.armed.store(true, Ordering::SeqCst);
        }
        let request_root = root.clone();
        let waiter = std::thread::spawn(move || {
            let reply = wire.request("catchUpLayer", json!({"root": request_root, "timeoutMs": 600_000}));
            (reply, wire)
        });
        if queued {
            enqueued_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&starts)).count(), previous_starts);
        } else {
            entered_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
            assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&starts)).count(), previous_starts + 1);
        }
        if removed {
            fs::remove_dir_all(&f.root).unwrap();
        }
        drop(release_tx);
        let (reply, mut wire) = waiter.join().unwrap();
        wire.close();
        serving.join().unwrap();
        if removed {
            assert!(!f.root.exists(), "gone root recreated: {}", f.root.display());
            assert!(registered_project_of(&f.state, &f.root).is_none(), "project record remains for {root}");
            assert!(project_layer_of(&f.state, &f.root).is_none(), "layer record remains for {root}");
            assert_eq!(reply["ok"], false, "{reply}");
            assert!(reply["error"].as_str().unwrap_or_default().contains(&root), "{reply}");
        } else {
            assert!(f.root.exists());
            assert!(registered_project_of(&f.state, &f.root).is_some());
            assert!(project_layer_of(&f.state, &f.root).is_some());
            assert_eq!(reply["ok"], true, "{reply}");
        }
    });
}

macro_rules! gone_case {
    ($name:ident, $queued:expr, $removed:expr) => {
        #[test]
        fn $name() {
            gone_during_catch_up($queued, $removed);
        }
    };
}

gone_case!(zit_a_queued_catch_up_of_a_gone_folder_cleans_up, true, true);
gone_case!(zit_a_running_catch_up_of_a_gone_folder_cleans_up, false, true);
gone_case!(zit_a_queued_catch_up_of_a_folder_still_there_keeps_its_records, true, false);
