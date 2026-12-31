// codechi:test zit
use super::builder_test_support::{idle_shared, layered_repo, repo};
use super::hold_key::HoldKey;
use super::layer_state_of::layer_state_of;
use crate::{JobKind, LayerState};
use ::watch_sync::WatchSyncError;

#[test]
fn layer_state_of_reads_failure_while_state_is_locked() {
    let (shared, _recorded) = idle_shared("busy-layer");
    let root = layered_repo("busy-layer-root");
    let key = HoldKey::of(&root, None);
    shared.lock().layer_failures.insert(key.clone(), "failed open".into());
    super::status_view_tests::assert_while_locked(
        &shared,
        || layer_state_of(&shared, &key.root, None),
        Ok(Some(LayerState::Failed { message: "failed open".into() })),
    );
}

mod integration {
    use super::*;

    #[test]
    fn a_cancelled_running_open_of_an_owed_own_layer_is_queued_not_running() {
        let (shared, _) = idle_shared("layer-cancelled-open");
        let root = layered_repo("layer-cancelled-root");
        let key = HoldKey::of(&root, None);
        {
            let mut state = shared.lock();
            state.layer_builds_owed.insert(key.clone());
            let id = state.queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            state.queue.lease_next().unwrap();
            state.cancellations.insert(id, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true)));
        }
        assert_eq!(layer_state_of(&shared, &key.root, None), Ok(Some(LayerState::Queued)));
    }

    #[test]
    fn layer_state_prioritizes_open_work_and_preserves_failures() {
        let (shared, _recorded) = idle_shared("layer-state");
        let plain = HoldKey::of(&repo("layer-state-plain"), None).root;
        assert_eq!(
            layer_state_of(&shared, &plain, None),
            Err(WatchSyncError::Failed(format!("{plain} has no layer of its own")))
        );
        let root = layered_repo("layer-state-root");
        let key = HoldKey::of(&root, None);
        let read = || layer_state_of(&shared, &key.root, None);
        assert_eq!(read(), Ok(None));
        shared.lock().queue.enqueue(JobKind::Open, &key.root, Some("alt"), &[]).unwrap();
        assert_eq!(read(), Ok(None));
        shared.lock().layer_builds_owed.insert(key.clone());
        assert_eq!(read(), Ok(Some(LayerState::Queued)));
        shared.lock().layer_builds_owed.remove(&key);
        shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
        assert_eq!(read(), Ok(Some(LayerState::Queued)));
        shared.lock().layer_failures.insert(key.clone(), "m".into());
        for _ in 0..2 {
            assert_eq!(read(), Ok(Some(LayerState::Failed { message: "m".into() })));
        }
        let mut state = shared.lock();
        let other = state.queue.lease_next().unwrap();
        state.queue.complete(&other.id).unwrap();
        state.queue.lease_next().unwrap();
        drop(state);
        assert_eq!(read(), Ok(Some(LayerState::Running)));
    }
}
