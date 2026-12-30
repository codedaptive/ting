// codechi:test zit
use super::builder_test_support::{idle_shared, layered_repo, repo};
use super::wait_for_bases::wait_for_bases;
use crate::JobKind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[test]
fn a_depth_change_during_graph_lookup_withdraws_the_open_and_releases_its_waiter() {
    use super::builder_test_support::default_key;
    use super::queue_open::queue_open;
    use ::watch_sync::WatchSyncError;

    let (shared, _) = idle_shared("graph-depth-change");
    let root = layered_repo("graph-depth-change");
    let key = default_key(root.to_str().unwrap());
    let mut state = shared.lock();
    queue_open(&mut state, &key).unwrap();
    let pending = state.queue.unclassified();
    state.queue.record_runners(crate::queue::classify_jobs(&shared.options.state_dir, pending));
    let runner = state.queue.pending_runners(&Default::default()).remove(0);
    let id = state.queue.state().waiting.remove(0).id;
    state.waiters.insert(id.clone(), 1);
    let service = Arc::downgrade(&shared);
    let checked = AtomicBool::new(false);
    state.queue.depth = Arc::new(move |_| {
        assert!(service.upgrade().unwrap().try_lock_state().is_some());
        checked.swap(true, Ordering::SeqCst).then_some(9)
    });
    let (state, ready) = wait_for_bases(&shared, state, &runner);
    assert!(!ready);
    assert!(state.queue.is_idle());
    assert!(!state.holds.contains_key(&key));
    assert!(matches!(state.outcomes.get(&id), Some(Err(WatchSyncError::Failed(message)))
        if message.contains("9 lineage levels")));
}

#[test]
fn a_layers_open_waits_on_one_graph_and_a_plain_open_waits_on_nothing() {
    for (name, layered) in [("graph-wait-layer", true), ("graph-wait-plain", false)] {
        let (shared, _recorded) = idle_shared(name);
        let root = if layered { layered_repo(name) } else { repo(name) };
        let mut state = shared.lock();
        state.queue.enqueue(JobKind::Open, root.to_str().unwrap(), None, &[]).unwrap();
        let pending = state.queue.unclassified();
        state.queue.record_runners(crate::queue::classify_jobs(&shared.options.state_dir, pending));
        let runner = state.queue.pending_runners(&Default::default()).remove(0);
        for _ in 0..2 {
            let (checked, ready) = wait_for_bases(&shared, state, &runner);
            state = checked;
            assert_eq!(ready, !layered, "{name}");
            let waiting = state.queue.state().waiting;
            let graphs = waiting.iter().filter(|job| job.kind == JobKind::BuildRootGraph).count();
            assert_eq!((waiting.len() - graphs, graphs), (1, usize::from(layered)), "{name}");
        }
    }
}
