// codechi:test zit
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use ::builder::BuilderService;

use crate::builder_process_support::{wait_until, LIMIT};
use crate::builder_service_support::{options, JobLines};
use crate::support::temp_tree;
use crate::worker_child::{command, init, pid, replies, roots};

#[cfg(unix)]
#[test]
fn zit_overrun_ends_only_its_worker() {
    let tree = temp_tree("worker-overrun");
    let roots = roots(&tree, &["a", "b", "c"]);
    let gate = tree.root.join("gate");
    std::fs::create_dir(&gate).unwrap();
    std::fs::write(gate.join("b"), b"go").unwrap();
    std::fs::write(gate.join("c"), b"go").unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&tree.root.join("state"), send, jobs.clone());
    opts.worker = Some(command(&gate, ""));
    opts.timing.cold_build_deadline = Duration::from_secs(3);
    opts.timing.deadline_grace = Duration::from_secs(1);
    let service = BuilderService::start(opts).unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| init(&service, 1, &roots[0]));
        let worker_pid = pid(&gate, "a");
        scope.spawn(|| init(&service, 2, &roots[1]));
        assert!(jobs.wait_ended_ok("cold-build", &roots[1]), "{:?}", jobs.all());
        assert!(jobs.wait_for(|lines| lines.iter().any(|line| {
            line.contains(&format!(" job end cold-build {} failed:", roots[0]))
                && line.to_lowercase().contains("deadline")
        })), "{:?}", jobs.all());
        assert!(wait_until(|| !Command::new("kill").args(["-0", &worker_pid.to_string()])
            .stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap().success()));
    });
    let lines = jobs.all();
    let b_start = lines.iter().position(|line| line.ends_with(&format!(" job start cold-build {}", roots[1]))).unwrap();
    let a_end = lines.iter().position(|line| line.contains(&format!(" job end cold-build {} failed:", roots[0]))).unwrap();
    assert!(b_start < a_end, "{lines:?}");
    let answers = replies(&messages, 2);
    assert_eq!(answers[&1]["ok"], false, "{:?}", answers[&1]);
    assert!(answers[&1]["error"].as_str().unwrap().to_lowercase().contains("deadline"), "{:?}", answers[&1]);
    assert_eq!(answers[&2]["ok"], true, "{:?}", answers[&2]);
    assert_eq!(answers[&2]["result"]["build"]["success"], true, "{:?}", answers[&2]);
    init(&service, 3, &roots[2]);
    assert!(jobs.wait_ended_ok("cold-build", &roots[2]), "{:?}", jobs.all());
    let answers = replies(&messages, 1);
    assert_eq!(answers[&3]["ok"], true, "{:?}", answers[&3]);
    assert_eq!(answers[&3]["result"]["build"]["success"], true, "{:?}", answers[&3]);
    service.stop(LIMIT);
}
