// codechi:test zit
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc::Receiver, Arc};
use std::time::Duration;

use ::builder::{BuilderRequest, BuilderService, WorkerCommand, WorkerJob};
use ::builder_process::{run_worker_with, WorkerHooks};
use serde_json::Value;

use crate::builder_process_support::wait_until;
use crate::builder_service_support::EVENT_HANG_GUARD;
use crate::support::{write, TempTree};

const GATE: &str = "CCTING_TEST_WORKER_GATE";
const RESERVE: &str = "CCTING_TEST_WORKER_RESERVE";

#[test]
#[ignore]
fn rit_worker_child() {
    let hooks = WorkerHooks {
        before_job: Some(Arc::new(|job, reservations| {
            let WorkerJob::ColdBuild { id, root, .. } = job;
            let gate = PathBuf::from(std::env::var_os(GATE).unwrap());
            let name = root.file_name().unwrap();
            std::fs::write(gate.join(format!("{}.pid", name.to_string_lossy())), std::process::id().to_string()).unwrap();
            if std::env::var_os(RESERVE).as_deref() == Some(name) {
                assert!(reservations.fit(id, 123, u64::MAX));
            }
            while !gate.join(name).exists() {
                std::thread::sleep(Duration::from_millis(25));
            }
        })),
    };
    std::process::exit(run_worker_with(std::io::stdin(), std::io::stdout(), hooks));
}

pub fn command(gate: &Path, reserve: &str) -> WorkerCommand {
    WorkerCommand {
        program: std::env::current_exe().unwrap(),
        args: ["--exact", "worker_child::rit_worker_child", "--ignored", "--nocapture", "-q", "--test-threads=1"]
            .into_iter().map(Into::into).collect(),
        envs: vec![(GATE.into(), gate.into()), (RESERVE.into(), reserve.into())],
    }
}

pub fn roots(tree: &TempTree, names: &[&str]) -> Vec<String> {
    names.iter().map(|name| {
        let root = tree.root.join(name);
        write(&root, "file.rs", "pub fn fixture() {}\n");
        std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
    }).collect()
}

pub fn pid(gate: &Path, name: &str) -> u32 {
    let path = gate.join(format!("{name}.pid"));
    assert!(wait_until(|| std::fs::read_to_string(&path).is_ok_and(|s| s.parse::<u32>().is_ok())));
    std::fs::read_to_string(path).unwrap().parse().unwrap()
}

pub fn init(service: &BuilderService, id: u64, root: &str) {
    service.handle(BuilderRequest::Init { id, root: root.into(), folder: None });
}

pub fn replies(messages: &Receiver<String>, count: usize) -> HashMap<u64, Value> {
    let mut replies = HashMap::new();
    while replies.len() < count {
        let value: Value = serde_json::from_str(&messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
        if let Some(id) = value["id"].as_u64() {
            replies.insert(id, value);
        }
    }
    replies
}
