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

use builder_holds::{await_job_until, Hold, HoldPhase};
use std::time::Instant;

#[test]
fn stale_jobs_cannot_write_to_a_new_hold_or_to_one_being_released() {
    let shared = fixture();
    let root = TempDir::new("held");
    let key = HoldKey::of(&root, None);
    let mut state = shared.lock();
    let mut hold = Hold::opening(3);
    hold.phase = HoldPhase::Held;
    hold.owner = true;
    state.holds.insert(key.clone(), hold);
    assert!(!state.is_live(&key, 2));
    assert!(state.is_live(&key, 3));
    state.hold_mut(&key, 3).unwrap().closed = true;
    assert!(!state.is_live(&key, 3));
}

#[test]
fn recovered_builds_are_busy_only_in_the_folder_the_job_named() {
    let root = TempDir::new("recover");
    let dir = TempDir::new("recover-state");
    let seeded = HoldKey::of(&root, Some("seeded"));
    let built = HoldKey::of(&root, Some("built"));
    let mut queue = BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap();
    for (kind, key) in [(JobKind::Seed, &seeded), (JobKind::ColdBuild, &built)] {
        queue.enqueue(kind, &key.root, key.folder.as_deref(), &[]).unwrap();
    }
    drop(queue);
    let state = ServiceState::new(BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap());
    assert!(state.building.contains(&seeded));
    assert!(state.building.contains(&built));
    assert!(!state.building.contains(&HoldKey::of(&root, None)));
}

#[test]
fn a_finished_retry_wins_over_the_deadline_and_the_last_waiter_releases_both_ids() {
    let shared = fixture();
    let mut state = shared.lock();
    state.retries.insert("old".into(), "retry".into());
    state.waiters.insert("retry".into(), 1);
    state.outcomes.insert("retry".into(), Ok(None));
    let (state, result) =
        await_job_until(&shared, state, "old", Some(Instant::now() - Duration::from_secs(1)), &|_| None);
    assert!(matches!(result, Ok(None)));
    assert!(state.waiters.is_empty() && state.outcomes.is_empty() && state.retries.is_empty());
}

#[test]
fn rit_a_release_waits_out_the_job_running_on_the_root_and_then_frees_writer_pid_and_hold() {
    use builder_holds::release_root;
    use host_lock_writer::{read_writer_lock, try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
    use store_location::database_path;
    use store_handle::Store;

    let root = TempDir::new("release-root-running-repo");
    let shared = fixture();
    let key = HoldKey::of(&root, None);
    let taken = try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
    assert!(matches!(taken, WriterAcquire::Acquired { .. }));
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    hold.owner = true;
    hold.store = Some(Arc::new(Store::open_writer(&database_path(&root)).unwrap()));
    let job = {
        let mut state = shared.lock();
        state.holds.insert(key.clone(), hold);
        state.queue.enqueue(JobKind::Sync, &key.root, None, &[]).unwrap();
        state.queue.lease().unwrap()
    };
    let releasing = {
        let (shared, key) = (shared.clone(), key.clone());
        std::thread::spawn(move || release_root(&shared, &key.root, None))
    };
    let mut state = shared.lock();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !state.holds[&key].closed {
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "release never marked the hold closed");
        state = shared.wait(state, left);
    }
    // Closed, and waiting for the job: it cannot return while the job runs.
    assert!(!releasing.is_finished());
    assert!(state.holds[&key].store.is_some(), "the index stays open for the job");
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE).map(|w| w.pid), Some(std::process::id()));
    state.queue.complete(&job.id).unwrap();
    drop(state);
    shared.notify();
    releasing.join().unwrap();
    assert_eq!(read_writer_lock(&root, WRITER_LOCK_FILE), None);
    assert!(shared.lock().holds.is_empty());
}
