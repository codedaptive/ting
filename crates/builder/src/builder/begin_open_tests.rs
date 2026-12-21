// codechi:test zit
mod integration {
    use super::super::begin_open::begin_open;
    use super::super::builder_test_support::{default_key, idle_shared};
    use super::super::fail_open::fail_open;
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase::{Failed, Opening};
    use crate::JobKind;

    #[test]
    fn absent_hold_queues_only_an_unfinished_overlay() {
        for (name, overlay, count) in [
            ("no hold, unfinished overlay layer", true, 1),
            ("no hold, plain index", false, 0),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let key = default_key("/r");
            assert_eq!(begin_open(&shared, &key, overlay), None, "{name}");
            let state = shared.lock();
            let jobs = state.queue.state().waiting;
            assert_eq!(jobs.len(), count, "{name}");
            if !overlay {
                assert!(!state.holds.contains_key(&key), "{name}");
                continue;
            }
            assert_eq!(jobs[0].kind, JobKind::Open, "{name}");
            assert_eq!(jobs[0].root, key.root, "{name}");
            assert_eq!(jobs[0].folder, key.folder, "{name}");
            assert_eq!(state.holds[&key].phase, Opening, "{name}");
        }
    }

    #[test]
    fn failed_open_queues_one_retry_only_for_an_overlay() {
        for (name, overlay, count) in [
            ("failed overlay, nothing owed", true, 1),
            ("failed plain index", false, 0),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let key = default_key("/r");
            let message = "stopped at its deadline";
            let mut state = shared.lock();
            state.next_generation = 2;
            state.holds.insert(key.clone(), Hold { phase: Failed(message.into()), ..Hold::opening(1) });
            if overlay {
                state.layer_failures.insert(key.clone(), message.into());
            }
            drop(state);

            assert_eq!(begin_open(&shared, &key, overlay), None, "{name}");
            let mut state = shared.lock();
            let jobs = state.queue.state().waiting;
            assert_eq!(jobs.len(), count, "{name}");
            if !overlay {
                continue;
            }
            assert_eq!(jobs[0].kind, JobKind::Open, "{name}");
            assert_eq!(jobs[0].root, key.root, "{name}");
            assert_eq!(jobs[0].folder, key.folder, "{name}");
            assert_eq!(state.holds[&key].phase, Opening, "{name}");
            let generation = state.holds[&key].generation;
            assert_ne!(generation, 1, "{name}");
            assert_eq!(state.layer_failures[&key], message, "{name}");

            let name = "second failure does not requeue";
            assert!(state.queue.lease_next().is_some(), "{name}");
            drop(state);
            assert_eq!(begin_open(&shared, &key, true), Some(generation), "{name}");
            assert!(fail_open(&shared, &key, generation, true, "stopped again".into()).is_err(), "{name}");
            let state = shared.lock();
            assert!(state.queue.state().waiting.is_empty(), "{name}");
            assert!(matches!(state.holds[&key].phase, Failed(_)), "{name}");
        }
    }
}
