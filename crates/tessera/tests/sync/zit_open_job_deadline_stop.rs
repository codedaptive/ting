// codechi:test zit

use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{BuilderRequest, BuilderService, BuilderTimings, QueueClock};
use ::host_lock::fault_log::{Fault, FaultLog, FaultReason};
use ::repo_state::GitVcs;
use ::store::{location::database_path, Store};

use crate::builder_service_support::{options, JobLines};
use crate::support::{git, temp_tree, write};

#[derive(Default)]
struct OpenClock(OnceLock<Instant>);

impl QueueClock for OpenClock {
    fn now_ms(&self) -> u64 {
        1_000_000 + self.0.get().map_or(0, |start| u64::try_from(start.elapsed().as_millis()).unwrap())
    }
}

struct DeadlineSignal {
    release: mpsc::Sender<()>,
    observed: mpsc::Sender<Instant>,
}

impl FaultLog for DeadlineSignal {
    fn record(&self, fault: &Fault) {
        if fault.reason == FaultReason::JobDeadline {
            let _ = self.observed.send(Instant::now());
            let _ = self.release.send(());
        }
    }
}

#[test]
fn zit_open_job_past_its_deadline_stops_within_the_grace() {
    let tree = temp_tree("open-job-deadline-stop");
    let base = tree.root.join("base");
    let layer = tree.root.join("layer");
    let state = tree.root.join("state");
    write(&base, "src/base.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let index_options = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();
    git(&base, &["worktree", "add", "-q", "--detach", layer.to_str().unwrap(), "HEAD"]);
    for n in 0..20_000 {
        write(&layer, &format!("src/added{n}.rs"), &format!("pub fn added{n}() {{}}\n"));
    }
    write(&layer, "src/base.rs", "pub fn changed() {}\n");
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&state, send, jobs.clone());
    let grace = Duration::from_millis(750);
    opts.timing = BuilderTimings {
        catch_up_deadline: Duration::from_millis(100), deadline_grace: grace, ..opts.timing
    };
    opts.env = Arc::new(|_| None);
    let clock = Arc::new(OpenClock::default());
    opts.clock = clock.clone();
    let (release, gate) = mpsc::channel();
    let (observed, deadline) = mpsc::channel();
    opts.fault_log = Arc::new(DeadlineSignal { release, observed });
    let gate = Mutex::new(gate);
    let watch_options = opts.watch_options.clone();
    opts.watch_options = Arc::new(move || {
        clock.0.get_or_init(Instant::now);
        let _ = gate.lock().unwrap().recv_timeout(Duration::from_secs(10));
        let mut options = watch_options();
        options.watch.probe.env.as_mut().unwrap().insert("CCTING_NO_WATCH".into(), "1".into());
        options
    });
    let root = layer.to_str().unwrap();
    let end_prefix = format!(" job end open {root} ");
    let (ended, end) = mpsc::channel();
    let forward = opts.job_log.clone();
    opts.job_log = Arc::new(move |line| {
        forward(line);
        if line.contains(&end_prefix) {
            let _ = ended.send((Instant::now(), line.to_owned()));
        }
    });
    let service = BuilderService::start(opts).unwrap();
    register_project_over(&state, &layer, &RegisterOptions {
        base: Some(base.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..Default::default()
    }, &vcs).unwrap();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None });
    let stopped = deadline.recv_timeout(Duration::from_secs(10));
    let completed = end.recv_timeout(Duration::from_secs(20));
    let deadline_exit = service.deadline_exit();
    service.stop(Duration::from_secs(30));

    let stopped = stopped.expect("open job did not reach its deadline");
    let (finished, line) = completed.expect("open job did not end within 20 seconds");
    assert!(line.contains(&format!(" job end open {root} failed: open job stopped at its deadline of 100 ms (CCTING_CATCH_UP_DEADLINE_MS)")), "{line}");
    assert!(deadline_exit.is_none(), "{deadline_exit:?}; job lines: {:?}", jobs.all());
    assert!(finished.duration_since(stopped) < grace, "open ended {:?} after the deadline stop, grace {grace:?}", finished.duration_since(stopped));
}
