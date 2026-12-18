// codechi:test zit
mod integration {
    use super::super::builder_test_support::idle_shared;
    use super::super::hold_key::HoldKey;
    use super::super::hold_phase::HoldPhase;
    use super::super::queue_open::queue_open;
    use crate::JobKind;

    #[test]
    fn queue_open_records_an_opening_generation_only_for_an_accepted_job() {
        for (name, closed) in [("queue-open", false), ("queue-open-closed", true)] {
            let (shared, _) = idle_shared(name);
            let mut state = shared.lock();
            let key = HoldKey { root: "/r".into(), folder: Some(".layer".into()) };
            if closed {
                state.queue.close();
            }
            let result = queue_open(&mut state, &key);
            let waiting = state.queue.state().waiting;
            if closed {
                assert!(result.is_err());
                assert!(state.holds.is_empty());
                assert!(waiting.is_empty());
                continue;
            }
            assert_eq!(waiting.len(), 1);
            assert_eq!(waiting[0].kind, JobKind::Open);
            assert_eq!(waiting[0].root, "/r");
            assert_eq!(waiting[0].folder.as_deref(), Some(".layer"));
            assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
            assert_eq!(state.holds[&key].generation, result.unwrap());
        }
    }
}
