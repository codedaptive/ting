// codechi:test zit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use ::builder::{BuilderPush, BuilderRequest, BuilderService, BuilderToServer};
use crate::builder_process_support::LIMIT;
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{temp_tree, write};

#[test]
fn cold_build_releases_its_reservation_when_it_finishes() {
    let tree = temp_tree("cold-reservation-released");
    let root = tree.root.join("repo");
    write(&root, "src/lib.rs", "pub fn fixture() {}\n");
    let root = std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned();
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    let (started, starts) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let seen = AtomicBool::new(false);
    let forward = opts.send.clone();
    opts.send = Arc::new(move |message| {
        forward(message);
        if matches!(message, BuilderToServer::Push(BuilderPush::Progress { progress, .. }) if progress.phase == ::index::IndexPhase::Parsing && progress.current_file.is_some())
            && !seen.swap(true, Ordering::SeqCst)
        {
            let _ = started.send(());
            let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
        }
    });
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        let service = &service;
        let root = &root;
        scope.spawn(move || service.handle(BuilderRequest::Init { id: 1, root: root.clone(), folder: None }));
        starts.recv_timeout(EVENT_HANG_GUARD).unwrap();
        assert!(service.cold_reserved_bytes() > 0);
        assert!(!jobs.ended_ok("cold-build", &root));
        release.send(()).unwrap();
    });
    assert!(jobs.wait_ended_ok("cold-build", &root));
    assert_eq!(service.cold_reserved_bytes(), 0);
    service.stop(LIMIT);
}
