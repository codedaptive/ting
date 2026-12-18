// codechi:test zit
use super::builder_test_support::idle_shared;
use super::push_queue_places::push_queue_places;
use super::{BuilderPush, BuilderToServer};
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_push_queue_places_sends_changes_to_all_waiters_and_forgets_departures() {
        let (shared, recorded) = idle_shared("push-queue-places");
        let mut state = shared.lock();
        let first = state.queue.enqueue(JobKind::ColdBuild, "/one", None, &[]).unwrap();
        state.queue.lease_next().unwrap();
        state.queue.enqueue(JobKind::ColdBuild, "/two", None, &[]).unwrap();
        let last = state.queue.enqueue(JobKind::ColdBuild, "/three", None, &[]).unwrap();
        let jobs = state.queue.unclassified();
        drop(state);
        let classified = crate::queue::classify_jobs(&shared.options.state_dir, jobs);
        let mut state = shared.lock();
        state.queue.record_runners(classified);
        state.progress_requests.insert(last.clone(), vec![7, 9]);
        state.progress_requests.insert(first.clone(), vec![3]);
        state.queue_places.insert(first.clone(), 0);
        state.queue_places.insert("detached".into(), 8);
        drop(state);
        push_queue_places(&shared);
        push_queue_places(&shared);
        let mut state = shared.lock();
        assert_eq!(state.queue_places.len(), 1);
        assert_eq!(state.queue_places[&last], 1);
        state.queue.complete(&first).unwrap();
        state.queue.lease_next().unwrap();
        drop(state);
        push_queue_places(&shared);
        let queued = |request, jobs_ahead| BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead });
        assert_eq!(recorded.sent.all(), [queued(7, 1), queued(9, 1), queued(7, 0), queued(9, 0)]);
    }
}
