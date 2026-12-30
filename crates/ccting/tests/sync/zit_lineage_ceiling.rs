// codechi:test zit
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ::store::location::database_path;
use ::store::Store;
use serde_json::json;

use crate::builder_process_support::{wait_for, writer_pid};
use crate::builder_service_support::in_process_with;
use crate::support::{git, temp_tree, write};

fn lineage(root: &Path, levels: usize) {
    write(root, "base.rs", "pub fn base() {}\n");
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    for n in 1..levels {
        let branch = format!("b{n}");
        let parent = if n == 1 { "main".to_owned() } else { format!("b{}", n - 1) };
        git(root, &["checkout", "-q", "-b", &branch]);
        git(root, &["config", &format!("branch.{branch}.ccvcslibparent"), &parent]);
        write(root, &format!("{branch}.rs"), &format!("pub fn {branch}() {{}}\n"));
        git(root, &["add", "."]);
        git(root, &["commit", "-q", "-m", &branch]);
    }
}

macro_rules! ceiling_rows {
    ($($name:ident: $levels:expr => $expected:expr),* $(,)?) => {$ (
        mod $name {
            use super::*;
            #[test]
            fn ensure_admission() {
                let tree = temp_tree(stringify!($name));
                let root = tree.root.join("repo");
                lineage(&root, $levels);
                let gate = tree.root.join("gate");
                let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
                    options.timing.open_wait = Duration::ZERO;
                    options.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE")
                        .then(|| gate.to_string_lossy().into_owned()));
                });
                let reply = wire.request("ensure", json!({"projectPath": root}));
                if let Some(levels) = $expected {
                    assert_eq!(reply["ok"], false, "{reply}");
                    assert_eq!(reply["errorName"], "LineageCeilingError", "{reply}");
                    assert!(reply["error"].as_str().unwrap().contains(&format!("{levels} lineage levels")), "{reply}");
                    assert_eq!(reply["result"], json!({"root": root, "levels": levels}));
                    assert_eq!(wire.request("queueEmpty", json!({}))["result"]["empty"], true);
                    assert!(jobs.all().is_empty(), "{:?}", jobs.all());
                    assert_eq!(writer_pid(&root), None);
                } else {
                    assert_eq!(reply["ok"], true, "{reply}");
                    assert!(matches!(reply["result"]["kind"].as_str(), Some("building" | "ready")), "{reply}");
                }
                std::fs::write(tree.root.join("gate"), "").unwrap();
                wire.close();
                serving.join().unwrap();
            }

        }
    )*};
}

ceiling_rows!(eight: 8 => None::<usize>, nine: 9 => Some(9usize));

macro_rules! queued_rows {
    ($($name:ident: $kind:literal),* $(,)?) => {$ (
        mod $name {
            use super::*;

            #[test]
            fn queued_job_is_dropped_after_lineage_deepens() {
                let tree = temp_tree(stringify!($name));
                let root = tree.root.join("repo");
                let sibling = tree.root.join("sibling");
                let state = tree.root.join("state");
                lineage(&root, 8);
                git(&root, &["worktree", "add", "-q", "--detach", sibling.to_str().unwrap(), "main"]);
                let store = Store::open_writer(&database_path(&sibling)).unwrap();
                store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
                store.close().unwrap();
                let gate = tree.root.join("gate");
                let gate_for_service = gate.clone();
                let logs = Arc::new(Mutex::new(Vec::<String>::new()));
                let captured = logs.clone();
                let (mut wire, jobs, serving) = in_process_with(&state, |options| {
                    options.log = Arc::new(move |line| captured.lock().unwrap().push(line.to_owned()));
                    options.timing.open_wait = Duration::ZERO;
                    options.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE")
                        .then(|| gate_for_service.to_string_lossy().into_owned()));
                });
                let _release = ReleaseGate(gate.clone());
                let root_text = root.to_str().unwrap();
                let reply = wire.request("ensure", json!({"projectPath": root_text}));
                assert_eq!(reply["result"]["kind"], "building", "{reply}");
                assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(" job start build-root-graph "))), "{:?}", jobs.all());
                git(&root, &["branch", "extra", "main"]);
                git(&root, &["config", "branch.extra.ccvcslibparent", "main"]);
                git(&root, &["config", "branch.b1.ccvcslibparent", "extra"]);
                std::fs::write(&gate, "").unwrap();
                // The queued open is withdrawn before it starts. Its refusal goes
                // to the service log, so there is no job-end event to wait for.
                let refusal = format!("{root_text} has 9 lineage levels");
                assert!(wait_for(|| logs.lock().unwrap().iter().any(|line| line.contains(&refusal))),
                    "{:?}", logs.lock().unwrap());
                let wire = RefCell::new(&mut wire);
                assert!(wait_for(|| wire.borrow_mut().request("queueEmpty", json!({}))["result"]["empty"] == true));
                assert!(!jobs.all().iter().any(|line| line.contains(&format!(" job start cold-build {root_text}"))), "{:?}", jobs.all());
                assert_eq!(writer_pid(&root), None);
                assert!(!database_path(&root).exists());
                assert!(!jobs.all().iter().any(|line| line.contains(&format!(" job start {} {root_text}", $kind))), "{:?}", jobs.all());
                let refused = wire.borrow_mut().request("ensure", json!({"projectPath": root_text}));
                assert_eq!(refused["errorName"], "LineageCeilingError", "{refused}");
                assert_eq!(refused["result"]["levels"], 9, "{refused}");
                wire.borrow_mut().close();
                serving.join().unwrap();
            }
        }
    )*};
}

queued_rows!(open: "open");

#[test]
fn zit_lineage_watch_past_the_ceiling_queues_no_sync() {
    let tree = temp_tree("lineage-watch-ceiling");
    let root = tree.root.join("repo");
    let state = tree.root.join("state");
    lineage(&root, 8);
    let logs = Arc::new(Mutex::new(Vec::<String>::new()));
    let captured = logs.clone();
    let (mut wire, jobs, serving) = in_process_with(&state, |options| {
        options.timing.open_wait = Duration::ZERO;
        options.log = Arc::new(move |line| captured.lock().unwrap().push(line.to_owned()));
    });
    let root_text = root.to_str().unwrap();
    let reply = wire.request("ensure", json!({"projectPath": root_text}));
    assert_eq!(reply["result"]["kind"], "building", "{reply}");
    assert!(jobs.wait_ended_ok("open", root_text), "{:?}", jobs.all());
    assert!(wait_for(|| logs.lock().unwrap().iter().any(|line| line == &format!("Lineage watch active for {root_text}"))));
    let wire = RefCell::new(&mut wire);
    assert!(wait_for(|| wire.borrow_mut().request("queueEmpty", json!({}))["result"]["empty"] == true));
    let mark = jobs.all().len();
    git(&root, &["branch", "extra", "main"]);
    git(&root, &["config", "branch.extra.ccvcslibparent", "main"]);
    git(&root, &["config", "branch.b1.ccvcslibparent", "extra"]);
    git(&root, &["commit", "--allow-empty", "-q", "-m", "move"]);
    let refused = format!("could not check freshness of {root_text}:");
    let sync_start = format!(" job start sync {root_text}");
    assert!(wait_for(|| logs.lock().unwrap().iter().any(|line| line.starts_with(&refused) && line.contains("lineage levels"))
        || jobs.all()[mark..].iter().any(|line| line.contains(&sync_start))), "{:?}", logs.lock().unwrap());
    assert!(!jobs.all()[mark..].iter().any(|line| line.contains(&sync_start)
        || (line.contains(&format!(" job end sync {root_text} ")) && line.contains("failed:"))), "{:?}", jobs.all());
    assert!(wait_for(|| wire.borrow_mut().request("queueEmpty", json!({}))["result"]["empty"] == true));
    wire.borrow_mut().close();
    serving.join().unwrap();
}

struct ReleaseGate(PathBuf);
impl Drop for ReleaseGate {
    fn drop(&mut self) { let _ = std::fs::write(&self.0, ""); }
}
