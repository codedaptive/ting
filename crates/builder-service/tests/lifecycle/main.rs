use builder_holds::BuilderServiceOptions;
use builder_protocol::{BuilderPush, BuilderReply, BuilderRequest, BuilderToServer};
use builder_queue::SystemClock;
use builder_service::BuilderService;
use shared::test_support::TempDir;
use serde_json::{json, Value};
use std::{
    fs,
    sync::{mpsc, Arc},
    time::Duration,
};
use store_location::database_path_in;
use store_handle::Store;
use watch_sync_hooks::WatchSyncOptions;
use watcher_policy::{WatchOptions, WatchProbe};

struct Service {
    builder: BuilderService,
    messages: mpsc::Receiver<BuilderToServer>,
    jobs: mpsc::Receiver<String>,
    logs: mpsc::Receiver<String>,
}

impl Service {
    fn start() -> Self {
        Self::start_with(|_| {})
    }

    fn start_with(configure: impl FnOnce(&mut BuilderServiceOptions)) -> Self {
        let state = TempDir::new("service");
        let (send, messages) = mpsc::channel();
        let (job_log, jobs) = mpsc::channel();
        let (log, logs) = mpsc::channel();
        let mut options = BuilderServiceOptions {
            state_dir: state.to_path_buf(),
            clock: Arc::new(SystemClock),
            timing: Default::default(),
            housekeeping: None,
            home: None,
            env: Arc::new(|_| None),
            send: Arc::new(move |msg| {
                let _ = send.send(msg.clone());
            }),
            job_log: Arc::new(move |line| {
                let _ = job_log.send(line.to_owned());
            }),
            log: Arc::new(move |line| {
                let _keep = &state;
                let _ = log.send(line.to_owned());
            }),
            watch_options: Arc::new(|| {
                let probe = WatchProbe { env: Some(Default::default()), is_wsl: Some(false) };
                let watch = WatchOptions { probe, debounce: Duration::from_millis(50), ..Default::default() };
                WatchSyncOptions { watch, ..Default::default() }
            }),
        };
        configure(&mut options);
        Self { builder: BuilderService::start(options).unwrap(), messages, jobs, logs }
    }

    fn request(&self, request: Value) -> Value {
        let request = BuilderRequest::from_line(&request.to_string()).unwrap();
        let id = request.id();
        self.builder.handle(request);
        let mut reports = 0;
        for message in self.messages.try_iter() {
            match message {
                BuilderToServer::Reply(reply) => {
                    assert_eq!(reply.id, id);
                    assert!(reply.ok, "{reply:?}");
                    if reply.result.as_ref().is_some_and(|r| r["outcome"] == "built") {
                        assert!(reports > 0);
                    }
                    return reply.result.unwrap_or(Value::Null);
                }
                BuilderToServer::Push(BuilderPush::Progress { request, .. }) => {
                    assert_eq!(request, id);
                    reports += 1;
                }
                _ => {}
            }
        }
        panic!("no reply to {id}");
    }
}

mod maintenance;
mod requests;
mod watching;

/// Keep the build's resolver sequential in a child so other tests keep their own configuration.
/// This also avoids querying the host memory budget when the pool is irrelevant to the test.
fn run_build_in_child() -> bool {
    if std::env::var("CCTING_NO_PARALLEL_RESOLVE").as_deref() == Ok("1") {
        return false;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env("CCTING_NO_PARALLEL_RESOLVE", "1")
        .output()
        .unwrap();
    assert!(output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed;"), "{output:?}");
    true
}
