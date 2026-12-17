use builder_holds::{BuilderServiceOptions, ServiceShared, ServiceState};
use builder_queue::{BuilderQueue, JobKind, SystemClock};
use shared::test_support::TempDir;
use std::sync::Arc;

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

use builder_ensure::{ensure_root, seed_worktree};
use builder_protocol::{EnsureOutcome, SeedOutcome};
use store_location::database_path_in;
use store_handle::Store;

#[test]
fn repeated_requests_share_the_build_but_another_folder_gets_its_own_job() {
    let shared = fixture();
    let root = TempDir::new("ensure");
    let path = root.to_str().unwrap();
    for folder in [None, None, Some("alternate")] {
        assert!(matches!(ensure_root(&shared, path, folder), EnsureOutcome::Building { .. }));
    }
    let jobs = shared.lock().queue.state().waiting;
    assert_eq!(jobs.len(), 2);
    assert!(jobs.iter().all(|job| job.kind == JobKind::ColdBuild));
    assert_eq!(jobs[0].folder, None);
    assert_eq!(jobs[1].folder.as_deref(), Some("alternate"));
}

#[test]
fn disabling_automatic_seeding_prevents_cold_builds_but_explicit_seed_checks_the_chosen_folder() {
    let mut shared = fixture();
    Arc::get_mut(&mut shared).unwrap().options.env = Arc::new(|key| (key == "CCTING_NO_AUTO_SEED").then(|| "1".into()));
    let root = TempDir::new("explicit-seed");
    Store::open_writer(&database_path_in(&root, Some("alternate"))).unwrap().close().unwrap();
    assert!(matches!(ensure_root(&shared, root.to_str().unwrap(), None), EnsureOutcome::NoIndex { .. }));
    assert_eq!(seed_worktree(&shared, &root, None), SeedOutcome::NoSibling);
    assert!(matches!(seed_worktree(&shared, &root, Some("alternate")), SeedOutcome::AlreadyIndexed { .. }));
    assert!(shared.lock().queue.state().waiting.is_empty());
}
