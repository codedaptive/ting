// codechi:test zit
mod integration {
    use super::super::builder_test_support::{default_key, idle_shared};
    use super::super::hold::Hold;
    use super::super::hold_phase::HoldPhase;
    use super::super::queue_follow_up_sync::queue_follow_up_sync;
    use crate::JobKind::{CatchUp, Open, Sync};

    #[test]
    fn queue_follow_up_sync_carries_the_waiters_ask() {
        for (name, kind, waiter, phase, queued, expected) in [
            ("waiting", Open, true, HoldPhase::Held, false, vec![Sync, Open]),
            ("unasked", Open, false, HoldPhase::Held, false, vec![Open]),
            ("failed", Open, true, HoldPhase::Failed("failed".into()), false, vec![Open]),
            ("existing", Open, true, HoldPhase::Held, true, vec![Sync, Open]),
            ("catch-up", CatchUp, true, HoldPhase::Held, false, vec![Open]),
        ] {
            let (shared, _) = idle_shared(&format!("follow-up-{name}"));
            let mut state = shared.lock();
            let key = default_key("/asked");
            state.queue.enqueue(kind, &key.root, None, &[]).unwrap();
            let job = state.queue.lease_next().unwrap();
            state.queue.enqueue(Open, "/older", None, &[]).unwrap();
            state.queue.ask(&key.root, None);
            if waiter {
                state.sync_waiters.insert(key.clone(), 1);
            }
            if queued {
                state.queue.enqueue(Sync, &key.root, None, &[]).unwrap();
            }
            let mut hold = Hold::opening(1);
            hold.phase = phase;
            state.holds.insert(key, hold);
            state.queue.complete(&job.id).unwrap();

            assert_eq!(queue_follow_up_sync(&mut state, &job), None, "{name}");
            let waiting = state.queue.state().waiting;
            assert_eq!(waiting.iter().map(|job| job.kind).collect::<Vec<_>>(), expected, "{name}");
        }
    }
}
