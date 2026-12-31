// codechi:test rit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use super::builder_test_support::{caught_up_or_hang, has_node, indexed_repo, service_with, settle, write, HANG};
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::root_key::root_key;
use super::{BuilderFreshness, BuilderPush, BuilderToServer};
use ::watcher::ChangeSet;
use super::builder_test_support::default_key;

fn freshness(message: &BuilderToServer) -> Option<&BuilderFreshness> {
    match message {
        BuilderToServer::Push(BuilderPush::Freshness { state, .. }) => Some(state),
        _ => None,
    }
}

mod integration {
    use super::*;

    // slow: opens a persistent queue and index, then observes the real poll and sync threads.
    #[test]
    fn rit_a_named_watch_change_pushes_pending_then_cleared_after_commit() {
        let root = indexed_repo("pending-push-repo");
        let key = root_key(&root);
        let gate = Arc::new(Mutex::new(None::<mpsc::Receiver<()>>));
        let gave_up = Arc::new(AtomicBool::new(false));
        let (job_gate, hook_gave_up) = (gate.clone(), gave_up.clone());
        let (service, recorded) = service_with("pending-push", |options| {
            let job_log = options.job_log.clone();
            // Parks the first watch-sync job that starts once the gate is set. It never panics on the runner thread:
            // past its hang guard it records that it gave up and lets the job run.
            options.job_log = Arc::new(move |line| {
                job_log(line);
                if !line.contains(" job start watch-sync ") {
                    return;
                }
                let Some(released) = job_gate.lock().unwrap().take() else { return };
                if released.recv_timeout(HANG) == Err(mpsc::RecvTimeoutError::Timeout) {
                    hook_gave_up.store(true, Ordering::SeqCst);
                }
            });
        });
        hold_root(&service.shared, &root, None);
        caught_up_or_hang(&service.shared, &key);
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        assert!(service.freshness(&root).unwrap().watching);
        assert!(service.freshness(&root).unwrap().degraded_reason.is_none());
        let watch = service.shared.lock().holds[&default_key(&key)].watch.clone().expect("the held root has a watcher");
        settle(&service, &recorded.jobs, &root);

        // Whichever watch-sync job of the root starts next is parked at its start, before it reads the edit; the
        // root's later syncs queue behind it, so the new file stays pending until the release however its events
        // arrive. The release sender drops before the service on unwind, so a failed wait frees the runner.
        let (release, released) = mpsc::channel();
        *gate.lock().unwrap() = Some(released);
        let from = recorded.sent.all().len();
        write(&root, "src/pending.rs", "pub fn pending_added() {}\n");
        watch.push_changes(ChangeSet { changed: vec!["src/pending.rs".into()], ..ChangeSet::default() });
        let pends = |message: &BuilderToServer| {
            freshness(message).is_some_and(|state| state.root == key && state.pending_files.iter().any(|path| path == "src/pending.rs"))
        };
        assert!(
            recorded.sent.wait_for_within(HANG, |sent| sent.iter().skip(from).any(pends)),
            "the named change is pushed as pending before the sync commits"
        );
        let pending_at = from + recorded.sent.all().iter().skip(from).position(pends).unwrap();

        assert!(!gave_up.load(Ordering::SeqCst), "hang guard: the parked watch-sync job waits for the test's release");
        release.send(()).unwrap();
        assert!(
            recorded.sent.wait_for_within(HANG, |sent| {
                sent.iter().skip(pending_at + 1).filter_map(freshness).any(|state| {
                    state.root == key
                        && state.degraded_reason.is_none()
                        && !state.pending_files.iter().any(|path| path == "src/pending.rs")
                })
            }),
            "a later freshness push no longer lists the file once its sync commits"
        );
        assert!(has_node(&root, "src/pending.rs", "pending_added"), "the cleared file's new node is in the store");
    }
}
