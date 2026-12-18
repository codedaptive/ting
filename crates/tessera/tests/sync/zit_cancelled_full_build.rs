// codechi:test zit

use std::sync::{mpsc, Arc, Mutex};

use ::builder::{registry::ProjectKind, BuilderPush, BuilderRequest, BuilderService, BuilderToServer};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store, StoreError};

use crate::builder_process_support::{wait_until, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write};

#[test]
fn zit_cancelled_full_build_leaves_no_full_index_in_the_overlay_folder() {
    let tree = temp_tree("cancelled-full-build-overlay");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "file.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "fixture"]);
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    let store = Store::open_writer(&database_path(&layer)).unwrap();
    store.finish_index_job(&Default::default(), &[], 1).unwrap();
    store.close().unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let (open_release, open_released) = mpsc::channel::<()>();
    let open_released = Mutex::new(open_released);
    let open_start = format!(" job start open {}", layer.display());
    let forward_log = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward_log(line);
        if line.ends_with(&open_start) {
            let _ = open_released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let forward = opts.send.clone();
    opts.send = Arc::new(move |message| {
        if matches!(message, BuilderToServer::Push(BuilderPush::Progress { request: 1, .. })) {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
        forward(message);
    });
    let service = BuilderService::start(opts).unwrap();
    let root = layer.to_str().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| service.handle(BuilderRequest::Index { id: 1, root: root.into(), folder: None, quiet: false }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        let db = database_path(&layer);
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.metadata(::index::INDEX_STATE_KEY).unwrap().as_deref(), Some("indexing"));
        drop(store);
        service.handle(BuilderRequest::Register {
            id: 2, root: root.into(), base: base.to_str().unwrap().into(), kind: ProjectKind::Overlay, folder: None,
        });
        loop {
            let reply: serde_json::Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == 2 {
                assert_eq!(reply["ok"], true, "{reply}");
                break;
            }
        }
        release.send(()).unwrap();
        drop(release);
        assert!(jobs.wait_for(|lines| lines.iter().any(|line|
            line.ends_with(&format!(" job end cold-build {root} failed: cancelled by overlay registration")))), "rule 10: {:?}", jobs.all());
        let safe = wait_until(|| !db.exists() || matches!(Store::open_reader(&db), Err(StoreError::OverlayNeedsBase { .. })));
        open_release.send(()).unwrap();
        assert!(safe, "rule 11: a full index survived cancellation");
    });
    assert!(jobs.wait_ended_ok("open", root), "rules 10, 11: {:?}", jobs.all());
    let error = Store::open_reader(&database_path(&layer)).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "rule 11: {error:?}");
    service.stop(LIMIT);
}
