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
            assert!(release_hold(&shared, &key, true));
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
        assert!(!release_hold(&shared, &key, true));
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
            assert!(release_hold(&service.shared, &default_key(&key), free_writer), "free_writer {free_writer}: the index is closed");
            assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), writer, "free_writer {free_writer}");
            assert!(service.shared.lock().holds.is_empty(), "free_writer {free_writer}");
        }
    }
}
