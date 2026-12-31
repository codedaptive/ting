// codechi:test rit
use super::builder_test_support::{default_key, indexed_repo, service};
use super::caught_up::caught_up;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::release_hold::release_hold;
use super::release_end::ReleaseEnd;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;

mod integration {
    use super::*;
    use super::super::builder_test_support::idle_shared;
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::request_layer_build::request_layer_build;

    #[test]
    fn release_queues_an_owed_layer_once() {
        use crate::JobKind;
        let rows = [
            ("release-owed", false, false, vec![JobKind::Open]),
            ("release-queued", true, false, vec![JobKind::Open]),
            ("release-base-with-sync-skips-writer-release", false, true, vec![JobKind::Sync, JobKind::Open]),
        ];
        for (name, waiting, sync, want) in rows {
            let (shared, _recorded) = idle_shared(name);
            let key = default_key("/r");
            {
                let mut state = shared.lock();
                let mut hold = Hold::opening(0);
                if sync {
                    hold.owner = true;
                    hold.phase = HoldPhase::Held;
                }
                state.holds.insert(key.clone(), hold);
                if sync {
                    state.queue.enqueue(crate::JobKind::Sync, &key.root, None, &[]).unwrap();
                    assert!(request_layer_build(&mut state, &key).is_ok());
                    assert!(state.layer_builds_owed.contains(&key), "{name}");
                    assert!(!state.queue.state().waiting.iter().any(|job| job.kind == crate::JobKind::Open), "{name}");
                } else {
                    state.layer_builds_owed.insert(key.clone());
                }
                if waiting {
                    state.queue.enqueue(crate::JobKind::Open, &key.root, None, &[]).unwrap();
                }
            }
            assert_eq!(release_hold(&shared, &key, !sync), ReleaseEnd::Closed);
            let state = shared.lock();
            assert!(!state.layer_builds_owed.contains(&key));
            assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
            assert_eq!(state.holds[&key].generation, 1);
            let jobs = state.queue.state().waiting;
            let kinds: Vec<_> = jobs.iter().map(|job| (job.kind, job.root.as_str())).collect();
            let want: Vec<_> = want.into_iter().map(|kind| (kind, "/r")).collect();
            assert_eq!(kinds, want, "{name}");
        }
    }

    #[test]
    fn a_stop_ends_the_wait_on_a_hold_another_release_is_closing() {
        let (shared, _recorded) = idle_shared("release-closing-stop");
        let key = default_key("/r");
        {
            let mut state = shared.lock();
            let mut hold = Hold::opening(0);
            hold.closed = true;
            state.holds.insert(key.clone(), hold);
            state.stopping = true;
        }
        assert_eq!(release_hold(&shared, &key, true), ReleaseEnd::Stopping);
        assert!(shared.lock().holds.contains_key(&key), "the other release still owns the hold");
    }

    #[test]
    fn release_reports_closed_without_a_hold_and_still_open_with_another_store_handle() {
        let (shared, _recorded) = idle_shared("release-missing");
        assert_eq!(release_hold(&shared, &default_key("/r"), true), ReleaseEnd::Closed);
        let root = indexed_repo("release-still-open");
        let (service, _) = service("release-still-open");
        let key = root.to_string_lossy().into_owned();
        assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
        caught_up(&service.shared, &key, None);
        let held = service.shared.lock().holds[&default_key(&key)].store.as_ref().unwrap().clone();
        assert_eq!(release_hold(&service.shared, &default_key(&key), true), ReleaseEnd::StillOpen);
        drop(held);
    }

    #[test]
    fn rit_a_release_keeps_or_frees_writer_pid_as_asked_and_drops_the_hold() {
        for (free_writer, writer) in [(false, Some(std::process::id())), (true, None)] {
            let root = indexed_repo(&format!("release-hold-repo-{free_writer}"));
            let (service, _) = service(&format!("release-hold-{free_writer}"));
            let key = root.to_string_lossy().into_owned();
            assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
            caught_up(&service.shared, &key, None);
            assert_eq!(release_hold(&service.shared, &default_key(&key), free_writer), ReleaseEnd::Closed, "free_writer {free_writer}: the index is closed");
            assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), writer, "free_writer {free_writer}");
            assert!(service.shared.lock().holds.is_empty(), "free_writer {free_writer}");
        }
    }
}
