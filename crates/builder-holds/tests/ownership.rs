use builder_holds::{BuilderServiceOptions, HoldKey, ServiceShared, ServiceState};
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

use builder_holds::{await_job_until, Hold, HoldPhase};
use std::time::Instant;

#[test]
fn stale_jobs_cannot_write_to_a_new_hold_or_to_one_being_released() {
    let shared = fixture();
    let root = temp_dir("held");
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
    let root = temp_dir("recover");
    let dir = temp_dir("recover-state");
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
