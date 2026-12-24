// codechi:test zit

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::ThreadId;

use ::builder::registry::{project_layer_of, register_project_over, ProjectKind, RegisterOptions};
use ::index::overlay::OverlayCurrency;
use ::repo_state::GitVcs;
use ::store::{location::database_path, schema::STORE_KIT_ID, LayeredStore, NodeReads, Store, StoreError};
use serde_json::json;

use crate::builder_service_support::{in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

struct BuildClock {
    armed: Mutex<Option<ThreadId>>,
    seen: AtomicBool,
    entered: mpsc::Sender<()>,
    release: Mutex<mpsc::Receiver<()>>,
}

impl ::builder::QueueClock for BuildClock {
    fn now_ms(&self) -> u64 {
        let mut armed = self.armed.lock().unwrap();
        if armed.as_ref() == Some(&std::thread::current().id()) {
            *armed = None;
            drop(armed);
            let _ = self.entered.send(());
            let _ = self.release.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
        ::builder::QueueClock::now_ms(&::builder::SystemClock)
    }
}

#[test]
fn zit_old_format_overlay_rebuilds_beside_the_live_one() {
    let tree = temp_tree("old-format-overlay");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    write(&layer, "own.rs", "pub fn own() {}\n");
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    let db = database_path(&layer);
    drop(LayeredStore::create(&db, Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap());
    let connection = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(connection.execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![10, STORE_KIT_ID],
    ).unwrap(), 1);
    drop(connection);
    let root = layer.to_str().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let clock = Arc::new(BuildClock {
        armed: Mutex::new(None),
        seen: AtomicBool::new(false),
        entered: entered_tx,
        release: Mutex::new(release_rx),
    });
    let start = format!(" job start open {root}");
    let (mut wire, jobs, serving) = in_process_with(&state, |options| {
        options.clock = clock.clone();
        let clock = clock.clone();
        let forward = options.job_log.clone();
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) && !clock.seen.swap(true, Ordering::SeqCst) {
                *clock.armed.lock().unwrap() = Some(std::thread::current().id());
            }
        });
    });
    let release = release_tx;
    let answer = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(answer["result"]["kind"], "building", "rule 56: {answer}");
    entered_rx.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let old_file_present = Store::needs_rebuild(&db);
    let rebuild = db.with_file_name("rebuild");
    let replacement_present = rebuild.join("ccting.db").is_file();
    let during = wire.request("ensure", json!({"projectPath": root}));
    let place = wire.request("queuePlace", json!({"root": root}));
    let expected_opens = if place["result"]["place"] == "queued" { 2 } else { 1 };
    release.send(()).unwrap();

    assert!(old_file_present, "old overlay disappeared while replacement was building");
    assert!(replacement_present, "replacement overlay was not built beside the old one");
    assert_eq!(during["result"]["kind"], "building", "{during}");
    let start = format!(" job start open {root}");
    let end = format!(" job end open {root} ok");
    assert!(jobs.wait_for(|lines| {
        let starts = lines.iter().filter(|line| line.ends_with(&start)).count();
        let ends = lines.iter().filter(|line| line.ends_with(&end)).count();
        starts >= expected_opens && ends == starts
    }), "rule 56: {:?}", jobs.all());
    assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start cold-build {root}"))), "rule 56: {:?}", jobs.all());
    let ready = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(ready["result"]["kind"], "ready", "{ready}");
    let record = project_layer_of(&state, &layer).unwrap();
    assert_eq!(record.kind, ProjectKind::Overlay);
    assert_eq!(PathBuf::from(record.base), base.canonicalize().unwrap());
    let error = Store::open_reader(&db).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "rule 56: {error:?}");
    let layered = LayeredStore::open(&db, Box::new(Store::open_reader(&database_path(&base)).unwrap())).unwrap();
    for name in ["base", "own"] {
        assert!(!layered.nodes_by_name(name).unwrap().is_empty(), "missing {name}");
    }
    assert_eq!(::builder::read_layer_currency(&state, &layer).unwrap(), Some(OverlayCurrency::Current));
    assert!(!rebuild.exists(), "rebuild directory was not removed");
    wire.close();
    serving.join().unwrap();
}
