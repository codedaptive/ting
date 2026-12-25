// codechi:test zit
use super::builder_test_support::idle_shared;
use super::queue_places_due::queue_places_due;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_places_start_after_assignment_and_count_only_waiting_jobs() {
        let (shared, _recorded) = idle_shared("queue-places-due");
        let mut state = shared.lock();
        state.queue.set_layer_jobs(1);
        let job = state.queue.enqueue(JobKind::CatchUp, "/root", None, &[]).unwrap();
        state.progress_requests.insert(job.clone(), vec![8]);
        let rebuild = state.queue.enqueue(JobKind::ColdBuild, "/root", Some("alt"), &[]).unwrap();
        state.rebuild_jobs.insert(rebuild.clone());
        state.progress_requests.insert(rebuild.clone(), vec![13]);
        assert!(queue_places_due(&mut state).is_empty());
        let pending = state.queue.unclassified();
        state.queue.record_runners(crate::queue::classify_jobs(&shared.options.state_dir, pending));
        let mut due = queue_places_due(&mut state);
        due.sort_unstable();
        assert_eq!(due, [(8, 0), (13, 1)]);
        state.progress_requests.get_mut(&job).unwrap().push(5);
        state.queue_places.remove(&job);
        assert_eq!(queue_places_due(&mut state), [(8, 0), (5, 0)]);
        state.queue.lease_next().unwrap();
        assert_eq!(queue_places_due(&mut state), [(13, 0)]);
        assert_eq!(state.queue_places.len(), 1);
        assert_eq!(state.queue_places[&rebuild], 0);
    }
}
