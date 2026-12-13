use crate::options::{BuilderClientOptions, BuilderClientTimings};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// The bound for short client test waits and timings.
pub const LIMIT: Duration = Duration::from_secs(10);

/// The client's log lines.
#[derive(Default)]
pub struct Logged {
    lines: Mutex<Vec<String>>,
    added: Condvar,
}

impl Logged {
    /// How many lines so far contain `text`.
    pub fn count(&self, text: &str) -> usize {
        self.lines.lock().unwrap().iter().filter(|l| l.contains(text)).count()
    }

    /// Waits until `count` lines contain `text`, at most `LIMIT`; whether they did.
    pub fn wait_for(&self, text: &str, count: usize) -> bool {
        let deadline = Instant::now() + LIMIT;
        let mut lines = self.lines.lock().unwrap();
        while lines.iter().filter(|l| l.contains(text)).count() < count {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            lines = self.added.wait_timeout(lines, deadline - now).unwrap().0;
        }
        true
    }
}

/// Options running `script` under `/bin/sh` on fast timings (restarts after 1 to 5 ms, waits bounded by `LIMIT`),
/// with the log recorded.
pub fn script(script: &str) -> (BuilderClientOptions, Arc<Logged>) {
    let logged = Arc::new(Logged::default());
    let sink = logged.clone();
    let options = BuilderClientOptions {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script.into()],
        envs: Vec::new(),
        timings: BuilderClientTimings {
            restart_min: Duration::from_millis(1),
            restart_max: Duration::from_millis(5),
            stable_run: LIMIT,
            up_wait: LIMIT,
            ensure_timeout: LIMIT,
            stop_wait: LIMIT,
        },
        log: Arc::new(move |line: &str| {
            sink.lines.lock().unwrap().push(line.to_string());
            sink.added.notify_all();
        }),
    };
    (options, logged)
}
