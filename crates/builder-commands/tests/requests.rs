use builder_holds::{BuilderServiceOptions, HoldKey, ServiceShared, ServiceState};
use builder_queue::{BuilderQueue, JobKind, SystemClock};
use shared::test_support::TempDir;
use std::{sync::Arc, time::Duration};

fn fixture() -> Arc<ServiceShared> {
    let state = TempDir::new("builder-fixture");
    let queue = BuilderQueue::open(&state, Arc::new(SystemClock)).unwrap();
    let options = BuilderServiceOptions {
        state_dir: state.to_path_buf(),
        home: None,
        clock: Arc::new(SystemClock),
        timing: Default::default(),
        housekeeping: None,
        watch_options: Arc::new(Default::default),
        env: Arc::new(|_| None),
        job_log: Arc::new(|_| {}),
        send: Arc::new(|_| {}),
        log: Arc::new(move |_| {
            let _keep = &state;
        }),
    };
    Arc::new(ServiceShared::new(options, ServiceState::new(queue)))
}

use builder_commands::{catch_up_layer, init_root, remove_index_root, sync_paths_root, sync_root};
use builder_holds::{Hold, HoldPhase};
use builder_protocol::CatchUpOutcome;
use tool_protocol::RefusalReason;
use builder_registry::{pin_project, registered_project_of};
use std::{fs, path::Path};
use store_location::database_path_in;
use store_handle::Store;
use watch_sync_errors::WatchSyncError;

fn hold(shared: &ServiceShared, root: &Path) {
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    hold.owner = true;
    shared.lock().holds.insert(HoldKey::of(root, None), hold);
}

#[test]
fn a_timed_out_catch_up_runs_later_and_a_new_call_joins_the_waiting_job() {
    let shared = fixture();
    let root = TempDir::new("timeout");
    let path = root.to_str().unwrap();
    assert!(matches!(sync_root(&shared, path, None), Err(WatchSyncError::NotHeld(_))));
    hold(&shared, &root);
    for _ in 0..2 {
        assert_eq!(catch_up_layer(&shared, path, Duration::ZERO, None).unwrap(), CatchUpOutcome::TimedOut);
    }
    let jobs = shared.lock().queue.state().waiting;
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].kind, JobKind::CatchUp);
}

#[test]
fn rejected_paths_never_queue_a_full_rescan() {
    let shared = fixture();
    let root = TempDir::new("guard");
    hold(&shared, &root);
    let paths = vec!["../x.rs".into(), "src/../x.rs".into(), root.join("file.rs").to_string_lossy().into_owned()];
    let answer = sync_paths_root(&shared, root.to_str().unwrap(), &paths, None).unwrap();
    assert!(answer.accepted.is_empty());
    assert_eq!(answer.refused.iter().map(|p| p.path.clone()).collect::<Vec<_>>(), paths);
    assert!(answer.refused.iter().all(|p| p.reason == RefusalReason::OutsideRoot));
    assert!(shared.lock().queue.state().waiting.is_empty());
}

#[test]
fn init_refuses_a_non_index_without_changing_the_file_or_keeping_the_writer_lock() {
    let shared = fixture();
    let root = TempDir::new("non-index");
    let db = database_path_in(&root, Some("alt"));
    fs::create_dir(db.parent().unwrap()).unwrap();
    fs::write(&db, "keep me").unwrap();
    assert!(init_root(&shared, root.to_str().unwrap(), Some("alt"), 1).is_err());
    assert_eq!(fs::read_to_string(&db).unwrap(), "keep me");
    assert!(!db.with_file_name("writer.pid").exists());
    assert!(shared.lock().building.is_empty());
}

#[test]
fn removing_a_named_index_leaves_the_default_and_the_registration_intact() {
    let shared = fixture();
    let root = TempDir::new("remove");
    let path = root.to_str().unwrap();
    let state = &shared.options.state_dir;
    let pinned = pin_project(state, &root).unwrap();
    for folder in [None, Some("alt")] {
        Store::open_writer(&database_path_in(&root, folder)).unwrap().close().unwrap();
    }
    assert!(remove_index_root(&shared, path, Some("alt")).unwrap());
    assert!(!root.join("alt").exists());
    assert!(database_path_in(&root, None).is_file());
    assert_eq!(registered_project_of(state, &root), Some(pinned));
    assert!(remove_index_root(&shared, path, None).unwrap());
    assert_eq!(registered_project_of(state, &root), None);
}
