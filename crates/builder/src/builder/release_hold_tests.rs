// codechi:test rit
use super::builder_test_support::{default_key, indexed_repo, service};
use super::caught_up::caught_up;
use super::hold_result::HoldResult;
use super::hold_root::hold_root;
use super::release_hold::release_hold;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;

mod integration {
    use super::*;
    use super::super::builder_test_support::idle_shared;
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;

    #[test]
    fn release_queues_an_owed_layer_once() {
        for (name, waiting) in [("release-owed", false), ("release-queued", true)] {
            let (shared, _recorded) = idle_shared(name);
            let key = default_key("/r");
            {
                let mut state = shared.lock();
                state.holds.insert(key.clone(), Hold::opening(0));
                state.layer_builds_owed.insert(key.clone());
                if waiting {
                    state.queue.enqueue(crate::JobKind::Open, &key.root, None, &[]).unwrap();
                }
            }
            assert!(release_hold(&shared, &key, true).closed());
            let state = shared.lock();
            assert!(!state.layer_builds_owed.contains(&key));
            assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
            assert_eq!(state.holds[&key].generation, 1);
            let jobs = state.queue.state().waiting;
            assert_eq!(jobs.len(), 1);
            assert_eq!(jobs[0].kind, crate::JobKind::Open);
        }
    }

    #[test]
    fn release_reports_an_owed_layer_as_closing_until_the_running_job_finishes() {
        let (shared, _recorded) = idle_shared("release-running-open");
        let key = default_key("/r");
        let id = {
            let mut state = shared.lock();
            state.holds.insert(key.clone(), Hold { phase: HoldPhase::Held, ..Hold::opening(0) });
            state.layer_builds_owed.insert(key.clone());
            state.queue.enqueue(crate::JobKind::CatchUp, "/r", None, &[]).unwrap();
            state.queue.lease_next().unwrap().id
        };
        std::thread::scope(|scope| {
            let release = scope.spawn(|| release_hold(&shared, &key, false));
            let mut state = shared.lock();
            for _ in 0..10 {
                if state.holds[&key].closed {
                    break;
                }
                state = shared.wait(state, std::time::Duration::from_secs(1));
            }
            let closed = state.holds[&key].closed;
            let layer = super::super::status_view::StatusView::new(&state).layer_state(&key);
            state.queue.complete(&id).unwrap();
            drop(state);
            shared.notify();
            assert!(release.join().unwrap().closed());
            assert!(closed);
            assert_eq!(layer, Some(crate::LayerState::Waiting {
                message: "the index of /r is being closed".into(),
            }));
        });
        let state = shared.lock();
        assert_eq!(state.holds[&key].generation, 1);
        assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
        let jobs = state.queue.state().waiting;
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].kind, crate::JobKind::Open);
        assert_eq!(jobs[0].root, "/r");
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
        assert!(!release_hold(&shared, &key, true).closed());
        assert!(shared.lock().holds.contains_key(&key), "the other release still owns the hold");
    }

    #[test]
    fn rit_a_release_keeps_or_frees_writer_pid_as_asked_and_drops_the_hold() {
        for (free_writer, writer) in [(false, Some(std::process::id())), (true, None)] {
            let root = indexed_repo(&format!("release-hold-repo-{free_writer}"));
            let (service, _) = service(&format!("release-hold-{free_writer}"));
            let key = root.to_string_lossy().into_owned();
            assert_eq!(hold_root(&service.shared, &root, None), HoldResult::Held);
            caught_up(&service.shared, &key, None);
            assert!(release_hold(&service.shared, &default_key(&key), free_writer).closed(), "free_writer {free_writer}: the index is closed");
            assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), writer, "free_writer {free_writer}");
            assert!(service.shared.lock().holds.is_empty(), "free_writer {free_writer}");
        }
    }
}
