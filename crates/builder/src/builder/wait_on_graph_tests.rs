// codechi:test zut
use super::graph_problem;
use crate::builder::graph_need::GraphNeed;
use crate::GraphTarget;

fn prepare() -> GraphNeed {
    let target = GraphTarget {
        repository: "/repo/.git".into(),
        dir: "/repo".into(),
        branch: "main".into(),
        commit: "c1".into(),
        parent: None,
        scope_digest: "s1".into(),
    };
    GraphNeed::Prepare(target, true)
}

#[test]
fn only_a_graph_that_cannot_arrive_releases_the_waiting_build() {
    let unread = || GraphNeed::Unread("could not read the graph registry".into());
    for (name, need, failed, active, problem) in [
        ("unread", Some(unread()), false, false, Some("could not read the graph registry")),
        ("failed", Some(prepare()), true, false, Some("failed")),
        ("failed, cached", None, true, false, Some("failed")),
        ("missing, so queued", Some(prepare()), false, false, None),
        ("being prepared", Some(prepare()), false, true, None),
        ("being prepared, cached", None, false, true, None),
        ("failed, retry queued", None, true, true, None),
        ("published", Some(GraphNeed::Ready(Vec::new())), false, false, None),
    ] {
        let got = graph_problem(need.as_ref(), failed, active);
        assert_eq!(got.is_some(), problem.is_some(), "{name}: {got:?}");
        assert!(got.unwrap_or_default().contains(problem.unwrap_or_default()), "{name}");
    }
}

#[test]
fn withdrawing_an_open_notifies_hold_waiters_without_closing_an_installed_hold() {
    use super::{withdraw_open, Hold, HoldKey, HoldPhase};
    use std::collections::HashMap;

    let key = HoldKey { root: "/layer".into(), folder: Some("alt".into()) };
    for (phase, waiters, expected) in [
        (HoldPhase::Opening, 2, Some(HoldPhase::Failed("over ceiling".into()))),
        (HoldPhase::Opening, 0, None),
        (HoldPhase::Held, 0, Some(HoldPhase::Held)),
    ] {
        let mut hold = Hold::opening(1);
        hold.phase = phase;
        hold.waiters = waiters;
        let mut holds = HashMap::from([(key.clone(), hold)]);
        withdraw_open(&mut holds, &key, "over ceiling");
        assert_eq!(holds.remove(&key).map(|hold| hold.phase), expected);
    }
}

mod integration {
    use super::*;
    use crate::builder::builder_test_support::{default_key, idle_shared};
    use crate::builder::wait_on_graph::wait_on_graph;
    use crate::JobKind;
    use std::path::Path;
    use std::sync::Arc;
    use ::watch_sync::WatchSyncError;

    macro_rules! waiters {
        ($($name:ident: $kind:expr),* $(,)?) => {$ (
            mod $name {
                use super::*;

                #[test]
                fn unread_graph_releases_waiter_as_not_held_and_keeps_job_queued() {
                    let (shared, _) = idle_shared(stringify!($name));
                    let mut state = shared.lock();
                    let id = state.queue.enqueue($kind, "/folder", None, &[]).unwrap();
                    state.waiters.insert(id.clone(), 1);
                    let (result, released) = wait_on_graph(
                        &mut state, &default_key("/folder"),
                        Some(GraphNeed::Unread("could not read the graph registry".into())),
                    );
                    assert!(result.is_ok() && released);
                    assert!(matches!(state.outcomes.get(&id), Some(Err(WatchSyncError::NotHeld(message)))
                        if message.contains("queued") && message.contains("could not read the graph registry")));
                    assert!(state.queue.state().waiting.iter().any(|job| job.id == id));
                }

                #[test]
                fn over_ceiling_graph_refusal_drops_waiting_layer() {
                    let (shared, _) = idle_shared(stringify!($name));
                    let mut state = shared.lock();
                    let id = state.queue.enqueue($kind, "/folder", None, &[]).unwrap();
                    state.queue.depth = Arc::new(|path| (path == Path::new("/folder")).then_some(9));
                    let (result, _) = wait_on_graph(&mut state, &default_key("/folder"), Some(prepare()));
                    assert!(result.is_err());
                    assert!(!state.queue.state().waiting.iter().any(|job| job.id == id));
                }
            }
        )*};
    }

    waiters!(open: JobKind::Open, cold_build: JobKind::ColdBuild);

    #[test]
    fn a_failed_graph_keeps_the_explicit_rebuild_and_its_queue_place() {
        use crate::builder::builder_test_support::repo;
        use crate::builder::close_held_root::take_locks;
        use crate::builder::status_view::StatusView;
        use crate::{read_writer_lock_in, QueuePlace};
        use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};

        let (shared, _) = idle_shared("blocked-explicit-rebuild");
        let root = repo("blocked-explicit-rebuild");
        assert!(take_locks(&root, None, false));
        let mut state = shared.lock();
        let key = default_key(root.to_string_lossy());
        let id = state.queue.enqueue(JobKind::ColdBuild, &key.root, None, &[]).unwrap();
        state.rebuild_jobs.insert(id.clone());
        state.explicit_builds.insert(key.clone());
        state.building.insert(key.clone());
        state.waiters.insert(id.clone(), 1);
        assert_eq!(
            StatusView::new(&state).queue_place(&key, true, &shared.options.state_dir),
            Some(QueuePlace::NotQueued)
        );
        let GraphNeed::Prepare(target, _) = prepare() else { unreachable!() };
        state.graph_failed.insert(target.key());
        state.graph_waits.insert(key.clone(), target.key());
        let (_, released) = wait_on_graph(&mut state, &key, None);
        assert!(released);
        assert!(read_writer_lock_in(&root, None, WRITER_LOCK_FILE).is_none());
        assert!(read_writer_lock_in(&root, None, REBUILD_LOCK_FILE).is_none());
        assert!(matches!(state.outcomes.get(&id), Some(Err(WatchSyncError::NotHeld(_)))));
        assert!(!state.explicit_builds.contains(&key));
        assert!(state.rebuild_jobs.contains(&id));
        assert!(state.building.contains(&key));
        assert_eq!(
            StatusView::new(&state).queue_place(&key, true, &shared.options.state_dir),
            Some(QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 })
        );
    }
}
