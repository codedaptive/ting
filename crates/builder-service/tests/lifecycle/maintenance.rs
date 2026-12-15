use super::{BuilderServiceOptions, Service};
use builder_holds::{ServiceShared, ServiceState};
use builder_maintenance::run_maintenance;
use builder_protocol::{MaintenanceReport, StepOutcome};
use builder_queue::{BuilderQueueError, MAINTENANCE_ROOT};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use watch_sync_errors::WatchSyncError;

const LONG: Duration = Duration::from_secs(30);

/// The four steps of a window with nothing held, in spec-17 order.
const STEPS: [&str; 4] = ["maintain-clean-up", "maintain-truncate-wal", "maintain-remove-gone", "maintain-pins"];

fn names(report: &MaintenanceReport) -> Vec<&str> {
    report.steps.iter().map(|step| step.step.as_str()).collect()
}

/// Wraps `options.job_log` so every line still reaches the recorder, and the first `job start maintain-pins` line
/// then says so on the returned receiver and waits for the returned sender (at most `LONG`). The runner writes that
/// line without the service lock, right before it runs the job, so the leased pins job holds the runner meanwhile.
fn blocking_job_log(options: &mut BuilderServiceOptions) -> (Receiver<()>, Sender<()>) {
    let (began, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (released, held) = (Mutex::new(released), AtomicBool::new(false));
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line: &str| {
        forward(line);
        if line.contains(" job start maintain-pins ") && !held.swap(true, Ordering::SeqCst) {
            let _ = began.send(());
            let _ = released.lock().unwrap().recv_timeout(LONG);
        }
    });
    (entered, release)
}

/// Waits on the service's change announcements until `check` holds for its state, at most `LONG`; whether it did.
fn wait_state(shared: &ServiceShared, check: impl Fn(&ServiceState) -> bool) -> bool {
    let deadline = Instant::now() + LONG;
    let mut state = shared.lock();
    while !check(&state) {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        state = shared.wait(state, deadline - now);
    }
    true
}

fn maintenance_waiting(state: &ServiceState) -> usize {
    state.queue.state().waiting.iter().filter(|job| job.kind.is_maintenance()).count()
}

#[test]
fn a_failed_or_not_available_step_does_not_stop_the_steps_after_it() {
    let service = Service::start();
    service.builder.shared().lock().queue.clean_up_error =
        Some(BuilderQueueError::Kit("injected clean-up failure".into()));
    let report = run_maintenance(service.builder.shared()).expect("a failed step is reported, not returned");
    assert_eq!(names(&report), STEPS);
    assert_eq!(service.builder.shared().lock().queue.clean_ups, 1);
    let failed = &report.steps[0].outcome;
    assert!(
        matches!(failed, StepOutcome::Failed(message) if message.contains("injected clean-up failure")),
        "{failed:?}"
    );
    assert_eq!(report.steps[1].outcome, StepOutcome::Done("no index is held by the builder".into()));
    assert_eq!(
        report.steps[2].outcome,
        StepOutcome::Done("tore down 0 gone roots, released 0 vanished held roots".into())
    );
    assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);
    let lines: Vec<_> = service.jobs.try_iter().collect();
    let ends: Vec<&String> = lines.iter().filter(|line| line.contains(" job end maintain-")).collect();
    assert_eq!(ends.len(), 3, "clean-up, remove-gone and pins each ran as a job: {lines:?}");
    let cleaned = format!(" job end maintain-clean-up {MAINTENANCE_ROOT} failed: ");
    assert!(ends[0].contains(&cleaned) && ends[0].contains("injected clean-up failure"), "{lines:?}");
    assert!(
        ends[2].contains(&format!(" job end maintain-pins {MAINTENANCE_ROOT} failed: not available: ")),
        "{lines:?}"
    );
}

#[test]
fn two_concurrent_windows_each_get_their_own_report_and_leave_nothing_kept() {
    let mut hold = None;
    let service = Service::start_with(|options| hold = Some(blocking_job_log(options)));
    let (entered, release) = hold.unwrap();
    let shared = service.builder.shared();
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(|| run_maintenance(shared));
        entered.recv_timeout(LONG).expect("the first window reaches its pins step");
        let second = scope.spawn(|| run_maintenance(shared));
        assert!(wait_state(shared, |state| maintenance_waiting(state) == 3), "the second window's jobs wait");
        release.send(()).unwrap();
        (first.join().unwrap().unwrap(), second.join().unwrap().unwrap())
    });
    assert_eq!(names(&first), STEPS);
    assert_eq!(names(&second), STEPS);
    for report in [&first, &second] {
        assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);
    }
    let state = shared.lock();
    assert!(state.waiters.is_empty(), "{:?}", state.waiters);
    assert!(state.outcomes.is_empty(), "{:?}", state.outcomes);
    assert!(state.maintenance.is_empty(), "{:?}", state.maintenance);
}

#[test]
fn stopping_while_a_window_waits_returns_an_error_and_releases_all_of_its_registrations() {
    let mut hold = None;
    let service = Service::start_with(|options| hold = Some(blocking_job_log(options)));
    let (entered, release) = hold.unwrap();
    let shared = service.builder.shared();
    let ids = std::thread::scope(|scope| {
        let first = scope.spawn(|| run_maintenance(shared));
        entered.recv_timeout(LONG).expect("the first window holds the runner in its pins step");
        let waiting = scope.spawn(|| run_maintenance(shared));
        assert!(wait_state(shared, |state| maintenance_waiting(state) == 3), "the interrupted window's jobs wait");
        let ids: Vec<String> = shared.lock().queue.state().waiting.iter().map(|job| job.id.clone()).collect();
        let stopping = scope.spawn(|| service.builder.stop(LONG));
        assert!(wait_state(shared, |state| state.stopping), "stop wakes the waiting window");
        assert_eq!(waiting.join().unwrap(), Err(WatchSyncError::Failed("the index builder is stopping".into())));
        release.send(()).unwrap();
        let _ = first.join().unwrap();
        stopping.join().unwrap();
        ids
    });
    assert!(wait_state(shared, |state| state.runner_done), "the outstanding job settled");
    let state = shared.lock();
    assert_eq!(ids.len(), 3);
    for id in &ids {
        assert!(!state.waiters.contains_key(id), "registration left for {id}");
        assert!(!state.outcomes.contains_key(id), "outcome left for {id}");
        assert!(!state.maintenance.contains_key(id), "maintenance outcome left for {id}");
    }
    assert!(state.waiters.is_empty(), "{:?}", state.waiters);
    assert!(state.outcomes.is_empty(), "{:?}", state.outcomes);
    assert!(state.maintenance.is_empty(), "{:?}", state.maintenance);
}
