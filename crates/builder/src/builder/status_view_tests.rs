// codechi:test zit
use std::sync::mpsc;
use std::time::Duration;

use super::service_shared::ServiceShared;

pub(super) fn assert_while_locked<T: Send + PartialEq + std::fmt::Debug>(
    shared: &ServiceShared,
    read: impl FnOnce() -> T + Send,
    expected: T,
) {
    std::thread::scope(|scope| {
        let (ready, locked) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let (send, answer) = mpsc::channel();
        scope.spawn(move || {
            let _state = shared.lock();
            ready.send(()).unwrap();
            let _ = wait.recv();
        });
        locked.recv().unwrap();
        scope.spawn(move || {
            let _ = send.send(read());
        });
        assert_eq!(answer.recv_timeout(Duration::from_secs(5)), Ok(expected));
        release.send(()).unwrap();
    });
}

#[test]
fn status_view_matches_locked_readers() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use super::builder_test_support::{idle_shared, repo};
    use super::hold::Hold;
    use super::hold_key::HoldKey;
    use super::layer_state_of::layer_state_of;
    use super::queue_place_of::queue_place_of;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::{JobKind, LayerState, QueuePlace};

    use ::index::{index_repo, IndexOptions, NoSearchSink};
    use ::store::{location::database_path_in, Store};

    let base = repo("view-base");
    let folder = Some("cg-alt");
    let store = Store::open_writer(&database_path_in(&base, folder)).unwrap();
    index_repo(&base, &store, &IndexOptions::default(), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(base.to_string_lossy().into_owned()),
        ..Default::default()
    };
    let first = QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 };
    for (name, kind, running, layer, place) in [
        ("open", Some(JobKind::Open), false, LayerState::Queued, first.clone()),
        ("opening", Some(JobKind::Open), true, LayerState::Running, QueuePlace::NotQueued),
        ("seed", Some(JobKind::Seed), false, LayerState::Queued, first),
        ("cold", Some(JobKind::ColdBuild), true, LayerState::Queued, QueuePlace::Running),
        ("rebuild", Some(JobKind::ColdBuild), false, LayerState::Queued, QueuePlace::NotQueued),
        ("waiting", None, false, LayerState::Waiting { message: "another writer".into() }, QueuePlace::NotQueued),
    ] {
        let (shared, _recorded) = idle_shared(&format!("view-{name}"));
        let root = repo(&format!("view-root-{name}"));
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        let key = HoldKey::of(&root, folder);
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut state = shared.lock();
            if let Some(kind) = kind {
                let id = state.queue.enqueue(kind, &key.root, folder, &[]).unwrap();
                if running {
                    state.queue.lease_next().unwrap();
                }
                if name == "opening" {
                    state.cancellations.insert(id, cancelled.clone());
                    state.layer_failures.insert(key.clone(), "failed".into());
                } else if name == "rebuild" {
                    state.rebuild_jobs.insert(id);
                }
            } else {
                state.holds.insert(key.clone(), Hold {
                    waits_for: Some("another writer".into()), ..Hold::opening(1)
                });
            }
            if kind != Some(JobKind::Open) {
                state.layer_builds_owed.insert(key.clone());
            }
        }
        assert_eq!(queue_place_of(&shared, &key.root, folder), place, "{name}");
        let view = shared.status_view();
        assert_eq!(view.queue_place(&key, true, &shared.options.state_dir).unwrap_or(QueuePlace::NotQueued), place, "{name}");
        assert_eq!(layer_state_of(&shared, &key.root, folder), Ok(Some(layer.clone())), "{name}");
        assert_eq!(view.layer_state(&key), Some(layer), "{name}");
        if name == "opening" {
            cancelled.store(true, Ordering::Release);
            let failed = LayerState::Failed { message: "failed".into() };
            assert_eq!(view.layer_state(&key), Some(failed.clone()));
            assert_eq!(layer_state_of(&shared, &key.root, folder), Ok(Some(failed)));
        }
    }
}

#[test]
fn status_view_counts_unclassified_cold_builds_on_other_roots() {
    use super::builder_test_support::idle_shared;
    use super::queue_place_of::queue_place_of;
    use crate::{JobKind, QueuePlace};

    let (shared, _recorded) = idle_shared("busy-cold-builds");
    {
        let mut state = shared.lock();
        for root in ["/one", "/two"] {
            state.queue.enqueue(JobKind::ColdBuild, root, None, &[]).unwrap();
        }
    }
    let read = || queue_place_of(&shared, "/two", None);
    let expected = QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 1 };
    assert_while_locked(&shared, read, expected.clone());
    assert_eq!(read(), expected);
}
