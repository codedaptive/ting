// codechi:test zit
mod integration {
    use super::super::await_registered_job::await_registered_job;
    use super::super::await_init_under_way::await_init_under_way;
    use super::super::builder_test_support::{idle_shared, idle_shared_with};
    use super::super::finish_job::finish_job;
    use super::super::hold_key::HoldKey;
    use super::super::queue_places_due::queue_places_due;
    use super::super::service_shared::ServiceShared;
    use super::super::{BuilderPush, BuilderToServer};
    use crate::JobKind;
    use ::watch_sync::WatchSyncError;
    use std::sync::{Arc, OnceLock, Weak};
    use std::time::Instant;

    #[test]
    fn zit_await_job_consumes_an_existing_registration_after_unlock() {
        let (shared, _recorded) = idle_shared("await-registered-job");
        shared.lock().waiters.insert("seed".into(), 1);
        shared.lock().outcomes.insert("seed".into(), Ok(None));
        let (state, outcome) = await_registered_job(&shared, shared.lock(), "seed", Some(Instant::now()), &|_| None);
        assert_eq!(outcome, Ok(None));
        assert!(state.waiters.is_empty());
        assert!(state.outcomes.is_empty());
    }

    #[test]
    fn zit_joiner_keeps_a_failure_during_place_delivery_and_only_pushes_changes_to_others() {
        let queued = |request| BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead: 0 });
        for (known, expected) in [(true, vec![queued(9)]), (false, vec![queued(7), queued(9)])] {
            let service = Arc::new(OnceLock::<Weak<ServiceShared>>::new());
            let target = service.clone();
            let (shared, recorded) = idle_shared_with("await-init-join", |options| {
                let send = options.send.clone();
                options.send = Arc::new(move |message| {
                    send(message);
                    if matches!(message, BuilderToServer::Push(BuilderPush::Queued { request: 9, .. })) {
                        let shared = target.get().unwrap().upgrade().unwrap();
                        let mut state = shared.lock();
                        assert!(queue_places_due(&mut state).is_empty());
                        let job = state.queue.lease_next().unwrap();
                        finish_job(&mut state, &job, Err(WatchSyncError::Failed("build refused".into())), None);
                    }
                });
            });
            service.set(Arc::downgrade(&shared)).unwrap();
            let root = &recorded.options.state_dir;
            let key = HoldKey::of(root, None);
            let mut state = shared.lock();
            let id = state.queue.enqueue(JobKind::ColdBuild, &key.root, None, &[]).unwrap();
            let pending = state.queue.unclassified();
            state.queue.record_runners(crate::queue::classify_jobs(&shared.options.state_dir, pending));
            state.progress_requests.insert(id.clone(), vec![7]);
            state.rebuild_jobs.insert(id.clone());
            if known {
                state.queue_places.insert(id.clone(), 0);
            }
            state.stopping = true;
            drop(state);
            assert_eq!(await_init_under_way(&shared, root, key, 9), Err(WatchSyncError::Failed("build refused".into())));
            assert_eq!(recorded.sent.all(), expected);
            let state = shared.lock();
            assert_eq!(state.progress_requests[&id], [7]);
            assert!(state.waiters.is_empty() && state.outcomes.is_empty());
        }
    }
}
