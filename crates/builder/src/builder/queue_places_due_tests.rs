// codechi:test zit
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
        state.rebuild_jobs.insert(rebuild.clone());
        state.progress_requests.insert(rebuild.clone(), vec![13]);
        let mut due = queue_places_due(&mut state);
        due.sort_unstable();
        assert_eq!(due, [(8, 0), (13, 1)]);
        state.progress_requests.get_mut(&job).unwrap().push(5);
        state.queue_places.remove(&job);
        assert_eq!(queue_places_due(&mut state), [(8, 0), (5, 0)]);
        state.queue.lease(crate::Runner::Second).unwrap();
        assert!(queue_places_due(&mut state).is_empty());
        assert_eq!(state.queue_places.len(), 1);
        assert_eq!(state.queue_places[&rebuild], 1);
    }
}
