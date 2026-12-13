use super::*;

/// Polls the public queue snapshot until `check` holds, at most `LONG`; the snapshot is the observation, not the wait.
fn wait_queue(service: &BuilderService, check: impl Fn(&QueueState) -> bool) -> QueueState {
    let deadline = Instant::now() + LONG;
    loop {
        let state = service.queue_state();
        if check(&state) {
            return state;
        }
        assert!(Instant::now() < deadline, "the expected jobs did not wait on the queue: {state:?}");
        // Polling cannot subscribe to the service's private change notification.
        std::thread::sleep(Duration::from_millis(10).min(deadline.saturating_duration_since(Instant::now())));
    }
}

/// Wraps `options.job_log` so every line still reaches its recorder, and the first `job start maintain-pins` line
/// then says so on the returned receiver and waits for the returned sender (at most `LONG`). The runner writes that
/// line without the service lock, right before it runs the job, so the leased pins job holds the runner meanwhile.
fn blocking_job_log(options: &mut BuilderServiceOptions) -> (Receiver<()>, Sender<()>) {
    let (began, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (began, released, held) = (Mutex::new(began), Mutex::new(released), AtomicBool::new(false));
    let forward = options.job_log.clone();
    options.job_log = Arc::new(move |line: &str| {
        forward(line);
        if line.contains(" job start maintain-pins ") && !held.swap(true, Ordering::SeqCst) {
            let _ = began.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv_timeout(LONG);
        }
    });
    (entered, release)
}

/// The reply to request `id` among the service's message lines, reading more into `seen` as needed (at most `LONG`).
fn reply_to(messages: &Receiver<String>, seen: &mut Vec<Value>, id: u64) -> Value {
    let deadline = Instant::now() + LONG;
    loop {
        if let Some(found) = seen.iter().find(|m| m["id"] == id) {
            return found.clone();
        }
        let line = messages.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("a reply");
        seen.push(serde_json::from_str(&line).unwrap());
    }
}

#[test]
fn rit_a_maintenance_window_queued_before_a_sync_lets_the_sync_finish_first_and_answers_every_step() {
    let tree = temp_tree("builder-service-maintenance");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let index_options = ::index_types::IndexOptions::default();
    ::index_build::index_repo(&repo, &store, &index_options, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
    let root = repo.to_string_lossy().into_owned();
    let (to_wire, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut service_options = options(&tree.root.join("state"), to_wire, jobs.clone());
    let (entered, release) = blocking_job_log(&mut service_options);
    let service = BuilderService::start(service_options).unwrap();
    let mut seen = Vec::new();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.clone(), anchor_root: None, folder: None });
    assert_eq!(reply_to(&messages, &mut seen, 1)["result"], json!({ "kind": "ready", "root": root }));
    service.handle(BuilderRequest::CaughtUp { id: 2, root: root.clone(), folder: None });

    std::thread::scope(|scope| {
        let service = &service;
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 3 }));
        entered.recv_timeout(LONG).expect("the first window reaches its pins step");
        scope.spawn(move || service.handle(BuilderRequest::RunMaintenance { id: 4 }));
        let queued = wait_queue(service, |state| {
            state.waiting.iter().filter(|job| job.kind.is_maintenance())
                .map(|job| (job.kind, job.root.as_str())).collect::<Vec<_>>()
                == [
                    (JobKind::MaintainCleanUp, MAINTENANCE_ROOT),
                    (JobKind::MaintainTruncateWal, root.as_str()),
                    (JobKind::MaintainRemoveGone, MAINTENANCE_ROOT),
                    (JobKind::MaintainPins, MAINTENANCE_ROOT),
                ]
        });
        let window_ids: Vec<String> = queued.waiting.iter().filter(|job| job.kind.is_maintenance())
            .map(|job| job.id.clone()).collect();
        let sync_root = root.clone();
        scope.spawn(move || service.handle(BuilderRequest::Sync { id: 5, root: sync_root, folder: None }));
        wait_queue(service, |state| {
            window_ids.iter().all(|id| state.waiting.iter().any(|job| &job.id == id))
                && state.waiting.iter().any(|job| job.kind == JobKind::Sync && job.root == root)
        });
        release.send(()).unwrap();
    });

    assert_eq!(reply_to(&messages, &mut seen, 3)["ok"], true);
    let synced = reply_to(&messages, &mut seen, 5)["result"].clone();
    assert_eq!(synced["filesChanged"], 0);
    let sync: SyncResult = serde_json::from_value(synced["sync"].clone()).expect("the whole sync result");
    assert_eq!((sync.success, sync.added, sync.modified, sync.removed), (true, vec![], vec![], vec![]));
    let answered = reply_to(&messages, &mut seen, 4);
    assert_eq!(answered["ok"], true, "{answered}");
    let report: MaintenanceReport = serde_json::from_value(answered["result"].clone()).unwrap();
    let steps: Vec<(&str, Option<&str>)> =
        report.steps.iter().map(|step| (step.step.as_str(), step.root.as_deref())).collect();
    assert_eq!(
        steps,
        [
            ("maintain-clean-up", None),
            ("maintain-truncate-wal", Some(root.as_str())),
            ("maintain-remove-gone", None),
            ("maintain-pins", None),
        ]
    );
    assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);

    let tails: Vec<String> = jobs.all().iter().map(|line| line.split_once(' ').unwrap().1.to_string()).collect();
    let released = tails.iter().position(|tail| tail.starts_with("job end maintain-pins ")).unwrap();
    // A watch-sync of the fixture's own file events can queue at any time; the order under test is the sync's and
    // the window's, so watch-sync jobs are left out.
    let starts: Vec<&String> = tails[released + 1..]
        .iter()
        .filter(|tail| tail.starts_with("job start ") && !tail.starts_with("job start watch-sync "))
        .collect();
    assert_eq!(starts.first().map(|tail| tail.as_str()), Some(format!("job start sync {root}").as_str()), "{tails:?}");
    assert_eq!(starts.len(), 5, "then the second window's four jobs: {tails:?}");
    service.stop(LONG);
}
