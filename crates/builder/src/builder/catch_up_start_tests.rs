// codechi:test zit
mod integration {
    use std::path::Path;
    use std::time::Instant;

    use super::super::builder_test_support::idle_shared;
    use super::super::catch_up_start::catch_up_start;
    use super::super::hold::Hold;
    use super::super::hold_key::HoldKey;
    use super::super::hold_phase::HoldPhase;
    use crate::JobKind;
    use ::watch_sync::WatchSyncError;

    #[test]
    fn start_queues_only_for_a_held_root() {
        let rows = [
            (Some(HoldPhase::Held), false, Ok(()), 1),
            (Some(HoldPhase::Opening), false, Ok(()), 0),
            (None, false, Err(WatchSyncError::NotHeld("/r is not held by the index builder".into())), 0),
            (
                Some(HoldPhase::Foreign { next_try: Instant::now() }),
                false,
                Err(WatchSyncError::LockUnavailable("/r is written by another process".into())),
                0,
            ),
            (Some(HoldPhase::Held), true, Err(WatchSyncError::Failed("the index builder is stopping".into())), 0),
        ];
        for (phase, stopping, expected, count) in rows {
            let (shared, _recorded) = idle_shared("catch-up-start");
            let key = HoldKey::of(Path::new("/r"), Some("cg-alt"));
            shared.lock().stopping = stopping;
            if let Some(phase) = phase {
                shared.lock().holds.insert(key.clone(), Hold { phase, ..Hold::opening(1) });
            }
            assert_eq!(catch_up_start(&shared, "/r", Some("cg-alt")), expected);
            let waiting = shared.lock().queue.state().waiting;
            assert_eq!(waiting.len(), count);
            for job in waiting {
                assert_eq!((job.kind, job.root, job.folder), (JobKind::CatchUp, key.root.clone(), key.folder.clone()));
            }
        }
    }
}
