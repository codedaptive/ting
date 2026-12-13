use builder_holds::{BuilderServiceOptions, ServiceShared, ServiceState};
use builder_queue::{BuilderQueue, JobKind, SystemClock};
use shared::test_repo::TempDir;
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

use builder_holds::await_job_until;
use builder_jobs::run_jobs;
use std::time::Instant;

#[test]
fn a_panicking_build_fails_its_waiters_and_the_runner_finishes_the_next_job() {
    let mut shared = fixture();
    Arc::get_mut(&mut shared).unwrap().options.env = Arc::new(|_| panic!("fixture panic"));
    let root = TempDir::new("job-panic");
    let mut state = shared.lock();
    let path = root.to_str().unwrap();
    let job = state.queue.enqueue(JobKind::ColdBuild, path, None, &[]).unwrap();
    let worker = shared.clone();
    let runner = std::thread::spawn(move || run_jobs(worker));
    let deadline = Some(Instant::now() + Duration::from_secs(30));
    let (mut state, result) = await_job_until(&shared, state, &job, deadline, &|_| None);
    let next = state.queue.enqueue(JobKind::MaintainCleanUp, "maintenance", None, &[]).unwrap();
    shared.notify();
    let (mut state, finished) = await_job_until(&shared, state, &next, deadline, &|_| None);
    state.stopping = true;
    drop(state);
    shared.notify();
    runner.join().unwrap();
    assert!(result.unwrap_err().message().contains("fixture panic"));
    assert!(finished.is_ok());
}

#[test]
fn rit_a_build_another_process_is_running_is_contention_not_a_failed_build() {
    use builder_folder::live_holder::LiveHolder;
    use builder_holds::HoldKey;
    use builder_jobs::job_with;
    use host_lock::writer::REBUILD_LOCK_FILE;
    use index::new_index_result;
    use std::cell::Cell;
    use watch_sync::WatchSyncError;

    let root = TempDir::new("cold-build-busy-repo");
    std::fs::write(root.join("a.rs"), "pub fn a() {}").unwrap();
    let other = LiveHolder::start();
    let shared = fixture();
    other.holds(&root, REBUILD_LOCK_FILE);
    let key = HoldKey::of(&root, None);
    shared.lock().building.insert(key.clone());
    let looked_up = Cell::new(false);
    let waited = Cell::new(false);
    let composed = Cell::new(false);
    let built = job_with(
        &shared,
        "job-1",
        &key.root,
        |name| {
            looked_up.set(true);
            (name == "CCTING_BUILDER_COLD_BUILD_DELAY_MS").then(|| "25".to_string())
        },
        |_| waited.set(true),
        |_, _, _, _, _, _| {
            composed.set(true);
            Ok(new_index_result(0, 0.0))
        },
    );
    assert_eq!(built, Err(WatchSyncError::LockUnavailable("another process holds rebuild.pid".into())));
    assert!(!looked_up.get(), "a rebuild.pid not taken never reads the knob");
    assert!(!waited.get(), "nor waits");
    assert!(!composed.get(), "nor builds");
    let state = shared.lock();
    assert!(state.building.is_empty() && state.failed_builds.is_empty(), "a later ensure asks again");
}
