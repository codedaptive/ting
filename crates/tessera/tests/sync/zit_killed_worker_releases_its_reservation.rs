// codechi:test zit
use std::collections::{HashMap, HashSet};
use std::process::Command;
use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderService, WorkerReservations};

use crate::builder_process_support::{wait_until, LIMIT};
use crate::builder_service_support::{options, JobLines};
use crate::support::temp_tree;
use crate::worker_child::{command, init, pid, replies, roots};

#[derive(Default)]
struct Book {
    state: Mutex<(HashMap<String, u64>, HashSet<String>)>,
}

impl WorkerReservations for Book {
    fn fit(&self, job: &str, estimate: u64, available: u64) -> bool {
        if estimate > available {
            return false;
        }
        self.state.lock().unwrap().0.insert(job.to_owned(), estimate);
        true
    }

    fn release(&self, job: &str) {
        let mut state = self.state.lock().unwrap();
        state.0.remove(job);
        state.1.insert(job.to_owned());
    }
}

#[cfg(unix)]
#[test]
fn zit_killed_worker_releases_its_reservation() {
    let tree = temp_tree("worker-killed-reservation");
    let roots = roots(&tree, &["a", "b"]);
    let gate = tree.root.join("gate");
    std::fs::create_dir(&gate).unwrap();
    std::fs::write(gate.join("b"), b"go").unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let book = Arc::new(Book::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.worker = Some(command(&gate, "a"));
    opts.reservations = book.clone();
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| init(&service, 1, &roots[0]));
        let worker_pid = pid(&gate, "a");
        assert!(wait_until(|| book.state.lock().unwrap().0.values().any(|value| *value == 123)));
        let job = book.state.lock().unwrap().0.iter().find(|(_, value)| **value == 123).unwrap().0.clone();
        assert!(Command::new("kill").args(["-9", &worker_pid.to_string()]).status().unwrap().success());
        assert!(wait_until(|| {
            let state = book.state.lock().unwrap();
            state.1.contains(&job) && state.0.values().sum::<u64>() == 0
        }));
        assert!(jobs.wait_for(|lines| lines.iter().any(|line|
            line.contains(&format!(" job end cold-build {} failed:", roots[0])))), "{:?}", jobs.all());
    });
    assert!(wait_until(|| !service.queue_state().running.iter().any(|job|
        job.kind == ::builder::JobKind::ColdBuild && job.root == roots[0])));
    let answers = replies(&messages, 1);
    assert_eq!(answers[&1]["ok"], false, "{:?}", answers[&1]);
    init(&service, 2, &roots[1]);
    assert!(jobs.wait_ended_ok("cold-build", &roots[1]), "{:?}", jobs.all());
    let answers = replies(&messages, 1);
    assert_eq!(answers[&2]["ok"], true, "{:?}", answers[&2]);
    assert_eq!(answers[&2]["result"]["build"]["success"], true, "{:?}", answers[&2]);
    service.stop(LIMIT);
}
