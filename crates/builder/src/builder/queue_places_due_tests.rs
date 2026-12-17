// codechi:test zit
use super::hold_key::HoldKey;
use super::builder_test_support::idle_shared;
use super::queue_places_due::queue_places_due;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_a_waiting_seed_at_the_front_reports_zero_again_when_a_request_joins() {
        let (shared, _recorded) = idle_shared("queue-places-due");
        let mut state = shared.lock();
        let job = state.queue.enqueue(JobKind::Seed, "/seed", None, &[]).unwrap();
        state.progress_requests.insert(job.clone(), vec![8]);
        let rebuild = state.queue.enqueue(JobKind::ColdBuild, "/seed", Some("alt"), &[]).unwrap();
        state.rebuild_keys.insert(HoldKey { root: "/seed".into(), folder: Some("alt".into()) });
        state.progress_requests.insert(rebuild, vec![13]);
        assert_eq!(queue_places_due(&mut state), [(8, 0)]);
        state.progress_requests.get_mut(&job).unwrap().push(5);
        state.queue_places.remove(&job);
        assert_eq!(queue_places_due(&mut state), [(8, 0), (5, 0)]);
        state.queue.lease(crate::Runner::Second).unwrap();
        assert!(queue_places_due(&mut state).is_empty());
        assert!(state.queue_places.is_empty());
    }
}
