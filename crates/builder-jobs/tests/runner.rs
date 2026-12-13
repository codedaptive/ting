use builder_holds::{BuilderServiceOptions, ServiceShared, ServiceState};
use builder_queue::{BuilderQueue, JobKind, SystemClock};
use repo_state::git::temp_dir;
use std::{sync::Arc, time::Duration};

fn fixture() -> Arc<ServiceShared> {
    let state = temp_dir("builder-fixture");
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
    let root = temp_dir("job-panic");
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
