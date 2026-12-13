use builder_holds::{BuilderServiceOptions, HoldKey, ServiceShared, ServiceState};
use builder_queue::{BuilderQueue, JobKind, SystemClock};
use repo_state::git::temp_dir;
use std::sync::Arc;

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

use builder_holds::{Hold, HoldPhase};
use builder_maintenance::maintenance_job;
use builder_protocol::StepOutcome;
use store::{location::database_path_in, Store};

#[test]
fn a_vanished_index_releases_the_held_folder_but_keeps_an_opening_one_and_an_existing_index() {
    let shared = fixture();
    let root = temp_dir("gone");
    Store::open_writer(&database_path_in(&root, Some("live"))).unwrap().close().unwrap();
    let key = |name| HoldKey::of(&root, Some(name));
    let mut state = shared.lock();
    for (name, phase) in [("gone", HoldPhase::Held), ("live", HoldPhase::Held), ("opening", HoldPhase::Opening)] {
        let mut hold = Hold::opening(1);
        hold.phase = phase;
        state.holds.insert(key(name), hold);
    }
    state.queue.enqueue(JobKind::MaintainRemoveGone, "maintenance", None, &[]).unwrap();
    let job = state.queue.lease().unwrap();
    drop(state);
    maintenance_job(&shared, &job).unwrap();
    let state = shared.lock();
    assert!(matches!(state.maintenance[&job.id], StepOutcome::Done(_)));
    assert!(!state.holds.contains_key(&key("gone")));
    assert!(state.holds.contains_key(&key("live")));
    assert!(state.holds.contains_key(&key("opening")));
}
