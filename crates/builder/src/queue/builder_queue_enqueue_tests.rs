// codechi:test zit
use persistence_kit::TypedValue;
use queuekit::{ObservationStatus, QueueBackend, QUEUE_KIT_TABLE_NAME};

use super::queue_test_support::open_queue;
use super::{JobKind, QueuedJob};

#[test]
fn queues_a_job_with_its_folder_and_paths_in_the_file() {
    for (name, folder) in [("enqueue", None), ("enqueue-folder", Some("cg-alt"))] {
        let (_dir, _clock, mut queue) = open_queue(name);
        let paths = vec!["src/a.rs".to_string(), "src/b.rs".to_string()];
        let id = queue.enqueue(JobKind::WatchSync, "/r", folder, &paths).unwrap();
        let expected = QueuedJob {
            id: id.clone(),
            kind: JobKind::WatchSync,
            root: "/r".into(),
            folder: folder.map(str::to_string),
            paths,
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
        };
        assert_eq!(queue.state().waiting, [expected], "{folder:?}");
        assert_eq!(queue.kit.backend().in_flight().unwrap()[0].id.0, id, "{folder:?}");
    }
}

#[test]
fn a_sync_of_a_root_with_one_waiting_shares_it_but_not_a_running_one() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-coalesce");
    queue.enqueue(JobKind::ColdBuild, "/cold", None, &[]).unwrap();
    queue.lease_next().unwrap();
    let first = queue.enqueue(JobKind::Sync, "/z", None, &[]).unwrap();
    assert_eq!(queue.enqueue(JobKind::Sync, "/z", None, &[]).unwrap(), first, "shared while it waits");
    assert_eq!(queue.kit.backend().in_flight().unwrap().len(), 2, "no second row written");
    assert_ne!(queue.enqueue(JobKind::Sync, "/y", None, &[]).unwrap(), first, "another root");
    let alt = queue.enqueue(JobKind::Sync, "/z", Some("cg-alt"), &[]).unwrap();
    assert_ne!(alt, first, "the same root under another folder");
    assert_eq!(queue.enqueue(JobKind::Sync, "/z", Some("cg-alt"), &[]).unwrap(), alt, "same root and folder");

    let cold = queue.state().running[0].id.clone();
    queue.complete(&cold).unwrap();
    assert_eq!(queue.lease_next().unwrap().id, first);
    let after = queue.enqueue(JobKind::Sync, "/z", None, &[]).unwrap();
    assert_ne!(after, first, "a sync asked for while one runs is its own job");
}

#[test]
fn closed_queue_refuses_enqueue_without_writing_a_row() {
    let (_dir, _clock, mut queue) = open_queue("enqueue-after-close");
    let before = queue.kit.backend().in_flight().unwrap().len();
    queue.close();
    let error = queue.enqueue(JobKind::ColdBuild, "/new", None, &[]).unwrap_err();
    assert_eq!(error.to_string(), "the index builder is stopping");
    assert_eq!(queue.kit.backend().in_flight().unwrap().len(), before, "no new queue row");
    assert!(queue.state().waiting.is_empty());
}

#[test]
fn watch_syncs_join_claimed_rows_and_retire_them_with_the_job() {
    for (action, reopen) in [("complete", false), ("fail", false), ("cancel", false), ("complete", true)] {
        let (dir, clock, mut queue) = open_queue(&format!("watch-{action}-{reopen}"));
        let a = queue.enqueue(JobKind::WatchSync, "/r", None, &["a.rs".into()]).unwrap();
        assert_eq!(queue.enqueue(JobKind::WatchSync, "/r", None, &["a.rs".into()]).unwrap(), a);
        assert_eq!(queue.kit.backend().in_flight().unwrap().len(), 1, "duplicate writes nothing");
        assert_eq!(queue.enqueue(JobKind::WatchSync, "/r", None, &["b.rs".into()]).unwrap(), a);
        assert_eq!(queue.kit.backend().in_flight().unwrap().len(), 2, "joined row remains claimed");
        assert!(queue.kit.backend().completed(None).unwrap().is_empty());
        if reopen {
            drop(queue);
            queue = super::BuilderQueue::open(&dir, clock.clone()).unwrap();
        }
        let waiting = queue.state().waiting;
        assert_eq!(waiting.len(), 1, "{action} reopen={reopen}");
        assert_eq!(waiting[0].id, a);
        assert_eq!(waiting[0].paths, ["a.rs", "b.rs"]);
        if action == "cancel" {
            queue.cancel_waiting(&a).unwrap();
        } else {
            assert_eq!(queue.lease_next().unwrap().id, a);
            if action == "complete" {
                queue.complete(&a).unwrap();
            } else {
                assert_eq!(queue.fail(&a, &::watch_sync::WatchSyncError::Failed("failed".into())), Ok(None));
                let rows = queue.starts.query(QUEUE_KIT_TABLE_NAME, None, &[], None, None).unwrap();
                assert_eq!(rows.len(), 2);
                for row in rows {
                    assert_eq!(row.values["signal_status"], TypedValue::Text(ObservationStatus::Blocked.raw().into()));
                }
            }
        }
        assert!(queue.kit.backend().in_flight().unwrap().is_empty(), "{action} reopen={reopen}");
        assert_eq!(queue.kit.backend().completed(None).unwrap().len(), 2, "{action} reopen={reopen}");
    }
}
