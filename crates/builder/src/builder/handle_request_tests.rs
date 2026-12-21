// codechi:test rit
use std::path::Path;
use std::sync::Arc;

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueBackend};

use super::builder_test_support::{default_key, idle_shared, indexed_repo, service};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::handle_request::{handle_request, reply};
use super::{BuilderReply, BuilderRequest, BuilderToServer, MaintenanceReport, StepOutcome, SyncAnswer};
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use crate::BUILDER_QUEUE_FILENAME;

fn last_reply(sent: &[BuilderToServer]) -> BuilderReply {
    sent.iter()
        .rev()
        .find_map(|message| match message {
            BuilderToServer::Reply(reply) => Some(reply.clone()),
            BuilderToServer::Push(_) => None,
        })
        .expect("a reply")
}

fn done_ids(state_dir: &Path) -> Vec<String> {
    let path = state_dir.join(BUILDER_QUEUE_FILENAME).to_string_lossy().into_owned();
    let backend = BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 };
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).unwrap());
    PersistenceKitBackend::new(storage).completed(None).unwrap().into_iter().map(|job| job.id.0).collect()
}

#[test]
fn clean_up_queue_runs_the_seam_answers_removed_zero_and_keeps_done_rows() {
    let (shared, recorded) = idle_shared("handle-request-clean-up");
    let done = {
        let mut state = shared.lock();
        let id = state.queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
        state.queue.lease_next().unwrap();
        state.queue.complete(&id).unwrap();
        id
    };
    assert_eq!(done_ids(&recorded.options.state_dir), [done.clone()]);

    handle_request(&shared, BuilderRequest::CleanUpQueue { id: 5 });

    assert_eq!(recorded.sent.all(), [BuilderToServer::Reply(reply(5, Ok(Some(serde_json::json!({ "removed": 0 })))))]);
    assert_eq!(shared.lock().queue.clean_ups, 1, "the queue's clean-up seam ran once");
    assert_eq!(done_ids(&recorded.options.state_dir), [done], "the done row stays");
}

#[test]
fn sync_place_reports_a_running_sync_or_no_result() {
    let (shared, recorded) = idle_shared("handle-sync-place");
    shared.lock().queue.enqueue(JobKind::Sync, "/one", Some("alt"), &[]).unwrap();
    shared.lock().queue.lease_next().unwrap();
    for (id, folder, expected) in [
        (8, Some("alt".into()), Some(serde_json::json!({ "place": "running" }))),
        (9, None, None),
    ] {
        handle_request(&shared, BuilderRequest::SyncPlace { id, root: "/one".into(), folder });
        assert_eq!(last_reply(&recorded.sent.all()), reply(id, Ok(expected)), "request {id}");
    }
}

#[test]
fn queue_place_reports_an_idle_root() {
    let (shared, recorded) = idle_shared("handle-request-place");
    handle_request(&shared, BuilderRequest::QueuePlace { id: 9, root: "/idle".into(), folder: None, ask: false });
    let answer = last_reply(&recorded.sent.all());
    assert_eq!(answer.id, 9);
    assert!(answer.ok);
    assert_eq!(answer.result, Some(serde_json::json!({ "place": "notQueued" })));
}

#[test]
fn an_asking_queue_place_moves_its_job_and_pushes_fresh_places_while_a_plain_one_reads() {
    use super::push_queue_places::push_queue_places;
    use super::BuilderPush;
    let (shared, recorded) = idle_shared("handle-request-ask");
    let mut state = shared.lock();
    state.queue.enqueue(JobKind::ColdBuild, "/one", None, &[]).unwrap();
    state.queue.lease_next().unwrap();
    let two = state.queue.enqueue(JobKind::ColdBuild, "/two", None, &[]).unwrap();
    let three = state.queue.enqueue(JobKind::ColdBuild, "/three", None, &[]).unwrap();
    let jobs = state.queue.unclassified();
    drop(state);
    let classified = crate::queue::classify_jobs(&shared.options.state_dir, jobs);
    let mut state = shared.lock();
    state.queue.record_runners(classified);
    state.progress_requests.insert(two.clone(), vec![5]);
    state.progress_requests.insert(three.clone(), vec![7]);
    drop(state);
    push_queue_places(&shared);
    let places = |shared: &super::service_shared::ServiceShared| {
        let state = shared.lock();
        (state.queue.jobs_ahead(&two), state.queue.jobs_ahead(&three))
    };
    let queued = |request, jobs_ahead| BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead });
    let pushes = |sent: Vec<BuilderToServer>, from: usize| -> Vec<BuilderToServer> {
        let mut pushed: Vec<_> =
            sent.into_iter().filter(|message| matches!(message, BuilderToServer::Push(_))).skip(from).collect();
        pushed.sort_by_key(|message| format!("{message:?}"));
        pushed
    };
    assert_eq!(pushes(recorded.sent.all(), 0), [queued(5, 0), queued(7, 1)]);
    handle_request(&shared, BuilderRequest::QueuePlace { id: 1, root: "/three".into(), folder: None, ask: false });
    assert_eq!(pushes(recorded.sent.all(), 2), [], "a plain queue place moves nothing");
    assert_eq!(places(&shared), (Some(0), Some(1)));
    handle_request(&shared, BuilderRequest::QueuePlace { id: 2, root: "/three".into(), folder: None, ask: true });
    assert_eq!(pushes(recorded.sent.all(), 2), [queued(5, 1), queued(7, 0)]);
    assert_eq!(places(&shared), (Some(1), Some(0)));
}

#[test]
fn a_requests_folder_names_the_hold_it_reaches() {
    let (shared, recorded) = idle_shared("handle-request-folder");
    let mut foreign = Hold::opening(1);
    foreign.phase = HoldPhase::Foreign { next_try: std::time::Instant::now() };
    shared.lock().holds.insert(default_key("/r"), foreign);

    let rows: [(Option<&str>, bool, Option<&str>); 2] =
        [(None, false, Some("LockUnavailableError")), (Some("cg-alt"), false, Some("NotHeldError"))];
    for (id, (folder, ok, error_name)) in (1..).zip(rows) {
        let folder = folder.map(str::to_owned);
        handle_request(&shared, BuilderRequest::CatchUpLayer { id, root: "/r".into(), timeout_ms: 50, folder });
        let answer = last_reply(&recorded.sent.all());
        assert_eq!((answer.id, answer.ok, answer.error_name.as_deref()), (id, ok, error_name));
    }
}

#[test]
fn catch_up_start_replies_without_a_result_for_the_requested_folder() {
    let (shared, recorded) = idle_shared("handle-request-start");
    shared.lock().holds.insert(default_key("/r"), Hold::opening(1));
    for (id, folder, ok) in [(1, None, true), (2, Some("cg-alt"), false)] {
        handle_request(&shared, BuilderRequest::CatchUpStart {
            id,
            root: "/r".into(),
            folder: folder.map(str::to_owned),
        });
        let answer = last_reply(&recorded.sent.all());
        assert_eq!((answer.id, answer.ok, answer.result), (id, ok, None));
    }
}

#[test]
fn s139_not_held_reply_names_and_preserves_error() {
    let answer = reply(7, Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (7, false, None));
    assert_eq!(answer.error.as_deref(), Some("/nowhere is not held by the index builder"));
    assert_eq!(answer.error_name.as_deref(), Some("NotHeldError"));
}

#[test]
fn s139_failed_reply_keeps_error_name() {
    let answer = reply(8, Err(WatchSyncError::Failed("sync failed".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (8, false, None));
    assert_eq!((answer.error.as_deref(), answer.error_name.as_deref()), (Some("sync failed"), Some("Error")));
}

#[test]
fn s139_lock_unavailable_reply_keeps_error_name() {
    let answer = reply(9, Err(WatchSyncError::LockUnavailable("held".into())));
    assert_eq!((answer.id, answer.ok, answer.result), (9, false, None));
    assert_eq!((answer.error.as_deref(), answer.error_name.as_deref()), (Some("held"), Some("LockUnavailableError")));
}

#[cfg(unix)]
#[test]
fn a_sync_of_a_root_another_process_holds_fails_naming_the_holder_never_as_synced() {
    use super::hold_key::HoldKey;
    use ::host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    let holder = std::os::unix::process::parent_id();
    let recorded_root = ::repo_state::git::temp_dir("handle-request-foreign-recorded");
    let lock = writer_pid_path(&recorded_root, WRITER_LOCK_FILE);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, format!("{{\"pid\":{holder},\"mode\":\"builder\",\"startedAt\":1}}\n")).unwrap();
    let unrecorded_root = ::repo_state::git::temp_dir("handle-request-foreign-unrecorded");
    let rows = [
        (recorded_root.to_path_buf(), format!("Ting writer lock held by PID {holder} (builder mode).")),
        (unrecorded_root.to_path_buf(), "Ting writer lock held by another process.".to_string()),
    ];
    for (id, (root, names)) in (1..).zip(rows) {
        let (shared, recorded) = idle_shared(&format!("handle-request-foreign-{id}"));
        let mut foreign = Hold::opening(1);
        foreign.phase = HoldPhase::Foreign { next_try: std::time::Instant::now() };
        shared.lock().holds.insert(HoldKey::of(&root, None), foreign);

        handle_request(&shared, BuilderRequest::Sync { id, root: root.to_string_lossy().into_owned(), folder: None });

        let answer = last_reply(&recorded.sent.all());
        let line = BuilderToServer::Reply(answer.clone()).to_line();
        let wire: BuilderReply = serde_json::from_str(&line).expect("the reply reads back from its line");
        assert_eq!(wire, answer, "{line}");
        assert_eq!((wire.id, wire.ok, wire.result), (id, false, None), "{line}");
        assert_eq!(wire.error_name.as_deref(), Some("LockUnavailableError"), "{line}");
        assert!(wire.error.as_deref().is_some_and(|m| m.starts_with(&names)), "{line}");
        assert!(recorded.jobs.all().iter().all(|l| !l.contains("job start sync")), "{line}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn layer_state_replies_with_the_named_folders_failure() {
        use crate::registry::{register_project, ProjectKind, RegisterOptions};
        let (shared, recorded) = idle_shared("handle-layer-state");
        let root = indexed_repo("handle-layer-root");
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(indexed_repo("handle-layer-base").to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        let key = super::super::hold_key::HoldKey::of(&root, Some("alt"));
        shared.lock().layer_failures.insert(key.clone(), "m".into());
        handle_request(&shared, BuilderRequest::LayerState { id: 17, root: key.root, folder: key.folder, ask: false });
        let answer = last_reply(&recorded.sent.all());
        assert_eq!((answer.id, answer.ok), (17, true));
        assert_eq!(answer.result, Some(serde_json::json!({"state":"failed","message":"m"})));
    }

    #[test]
    fn zit_queue_empty_reports_idle_then_waiting() {
        let (shared, recorded) = idle_shared("handle-request-empty");
        handle_request(&shared, BuilderRequest::QueueEmpty { id: 7 });
        assert_eq!(last_reply(&recorded.sent.all()), reply(7, Ok(Some(serde_json::json!({ "empty": true })))));

        shared.lock().queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
        handle_request(&shared, BuilderRequest::QueueEmpty { id: 8 });
        assert_eq!(last_reply(&recorded.sent.all()), reply(8, Ok(Some(serde_json::json!({ "empty": false })))));
    }

    #[test]
    fn rit_each_request_gets_one_reply_with_its_id() {
        let root = indexed_repo("handle-request-repo");
        let (service, recorded) = service("handle-request");
        let key = root.to_string_lossy().into_owned();
        handle_request(&service.shared, BuilderRequest::Ensure { id: 1, project_path: key.clone(), anchor_root: None, folder: None });
        let ensured = last_reply(&recorded.sent.all());
        assert_eq!((ensured.id, ensured.ok), (1, true));
        assert_eq!(ensured.result, Some(serde_json::json!({ "kind": "ready", "root": key })));
        handle_request(&service.shared, BuilderRequest::CaughtUp { id: 2, root: key.clone(), folder: None });
        assert_eq!(last_reply(&recorded.sent.all()), reply(2, Ok(None)));
        handle_request(&service.shared, BuilderRequest::Sync { id: 3, root: key.clone(), folder: None });
        let synced = last_reply(&recorded.sent.all()).result.expect("a sync result");
        assert_eq!(synced["filesChanged"], 0);
        let sync: SyncAnswer = serde_json::from_value(synced["sync"].clone()).expect("the whole sync result");
        assert_eq!((sync.success, sync.added, sync.modified, sync.removed), (true, vec![], vec![], vec![]));
        handle_request(&service.shared, BuilderRequest::Release { id: 4, root: key, folder: None });
        assert_eq!(last_reply(&recorded.sent.all()), reply(4, Ok(None)));
    }

    #[test]
    fn a_failure_names_its_error_as_the_forks_client_reads_it() {
        let (service, recorded) = service("handle-request-failed");
        handle_request(&service.shared, BuilderRequest::Sync { id: 7, root: "/nowhere".into(), folder: None });
        let failed = last_reply(&recorded.sent.all());

        assert_eq!((failed.id, failed.ok, failed.error_name.as_deref()), (7, false, Some("NotHeldError")));
        assert_eq!(failed.error.as_deref(), Some("/nowhere is not held by the index builder"));
    }

    #[test]
    fn run_maintenance_replies_ok_with_the_windows_report_as_json() {
        let (service, recorded) = service("handle-request-maintenance");
        handle_request(&service.shared, BuilderRequest::RunMaintenance { id: 6 });
        let answered = last_reply(&recorded.sent.all());
        assert_eq!((answered.id, answered.ok, answered.error.as_deref()), (6, true, None));
        let report: MaintenanceReport = serde_json::from_value(answered.result.expect("a report")).unwrap();
        let names: Vec<&str> = report.steps.iter().map(|step| step.step.as_str()).collect();
        assert_eq!(
            names,
            ["maintain-clean-up", "maintain-truncate-wal", "maintain-remove-gone", "maintain-pins"]
        );
        assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);
    }
}
