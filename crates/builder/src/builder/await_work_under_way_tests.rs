// codechi:test rit
use super::await_work_under_way::await_work_under_way;
use super::under_way_end::UnderWayEnd;
use super::builder_test_support::{default_key, idle_shared};
use crate::JobKind;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_await_work_under_way_answers_how_the_work_ended() {
        let key = default_key("/r");
        // (name, `key` in `building`, the service stopping, a seed of `key` queued with its outcome recorded)
        for (name, building, stopping, queued) in [
            ("idle", false, false, false),
            ("stopping", true, true, false),
            ("job-ended", true, false, true),
        ] {
            let (shared, _) = idle_shared(&format!("await-under-way-{name}"));
            let mut state = shared.lock();
            if building {
                state.building.insert(key.clone());
            }
            state.stopping = stopping;
            let queued_id = queued.then(|| {
                let id = state.queue.enqueue(JobKind::Seed, &key.root, None, &[]).unwrap();
                state.outcomes.insert(id.clone(), Err(WatchSyncError::Failed("seed failed".into())));
                id
            });

            let end = await_work_under_way(&shared, state, &key);
            match (name, end) {
                ("idle", UnderWayEnd::NothingQueued) | ("stopping", UnderWayEnd::Stopping) => {}
                ("job-ended", UnderWayEnd::JobEnded { state, id, outcome }) => {
                    assert_eq!(Some(id), queued_id, "{name}: the queued job's id");
                    assert_eq!(outcome, Err(WatchSyncError::Failed("seed failed".into())), "{name}");
                    assert!(state.waiters.is_empty(), "{name}: the waiter left: {:?}", state.waiters);
                }
                _ => panic!("{name}: the wait ended the wrong way"),
            };
        }
    }
}
