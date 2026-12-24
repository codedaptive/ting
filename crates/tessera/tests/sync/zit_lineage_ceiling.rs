// codechi:test zit
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::repo_state::GitVcs;
use ::store::location::database_path;
use ::store::{LayeredStore, Store, StoreError};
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

            #[test]
            fn open_layer_base() {
                let tree = temp_tree(stringify!($name));
                let state = tree.root.join("state");
                let base = tree.root.join("base");
                lineage(&base, 1);
                Store::open_writer(&database_path(&base)).unwrap().close().unwrap();
                let mut previous = base.clone();
                for n in 1..$levels {
                    let root = tree.root.join(format!("layer-{n}"));
                    git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
                    register_project_over(&state, &root, &RegisterOptions {
                        kind: Some(ProjectKind::Overlay), base: Some(previous.to_str().unwrap().into()),
                        ..Default::default()
                    }, &GitVcs::default()).unwrap();
                    let below = ::builder::open_layer_base(&state, &previous, None).unwrap();
                    drop(LayeredStore::create(&database_path(&root), below).unwrap());
                    previous = root;
                }
                let opened = ::builder::open_layer_base(&state, &previous, None);
                if $expected.is_some() {
                    assert!(matches!(opened, Err(StoreError::Unreadable { .. })));
                } else {
                    assert!(opened.is_ok());
                }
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
                if $kind == "open" {
                    register_project_over(&state, &root, &RegisterOptions {
                        kind: Some(ProjectKind::Overlay), base: Some(sibling.to_str().unwrap().into()),
                        ..Default::default()
                    }, &GitVcs::default()).unwrap();
                }
                let gate = tree.root.join("gate");
                let gate_for_service = gate.clone();
                let (mut wire, jobs, serving) = in_process_with(&state, |options| {
                    options.timing.open_wait = Duration::ZERO;
                    options.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE")
                        .then(|| gate_for_service.to_string_lossy().into_owned()));
                });
                let _release = ReleaseGate(gate.clone());
                let root_text = root.to_str().unwrap();
                let reply = wire.request("ensure", json!({"projectPath": root_text}));
                assert_eq!(reply["result"]["kind"], "building", "{reply}");
                assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start {} {root_text}", $kind)))), "{:?}", jobs.all());
                git(&root, &["branch", "extra", "main"]);
                git(&root, &["config", "branch.extra.ccvcslibparent", "main"]);
                git(&root, &["config", "branch.b1.ccvcslibparent", "extra"]);
                std::fs::write(&gate, "").unwrap();
                assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(&format!(" job end {} {root_text} ", $kind)))), "{:?}", jobs.all());
                assert!(jobs.all().iter().any(|line| line.contains(&format!(" job end {} {root_text} failed:", $kind)) && line.contains("lineage levels")), "{:?}", jobs.all());
                let wire = RefCell::new(&mut wire);
                assert!(wait_for(|| wire.borrow_mut().request("queueEmpty", json!({}))["result"]["empty"] == true));
                assert_eq!(writer_pid(&root), None);
                assert!(!database_path(&root).exists());
                assert_ne!(wire.borrow_mut().request("ensure", json!({"projectPath": root_text}))["result"]["kind"], "ready");
                wire.borrow_mut().close();
                serving.join().unwrap();
            }
        }
    )*};
}

queued_rows!(open: "open", seed: "seed");

struct ReleaseGate(PathBuf);
impl Drop for ReleaseGate {
    fn drop(&mut self) { let _ = std::fs::write(&self.0, ""); }
}

#[test]
fn queued_job_is_dropped_after_lineage_deepens() {
    let tree = temp_tree("ceiling-deepening");
    let root = tree.root.join("repo");
    lineage(&root, 8);
    let root_text = root.to_str().unwrap();
    let gate = tree.root.join("gate");
    let gate_for_service = gate.clone();
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
        options.timing.open_wait = Duration::ZERO;
        options.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE")
            .then(|| gate_for_service.to_string_lossy().into_owned()));
    });
    let _release = ReleaseGate(gate.clone());
    let reply = wire.request("ensure", json!({"projectPath": root_text}));
    assert_eq!(reply["result"]["kind"], "building", "{reply}");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start cold-build {root_text}")))), "{:?}", jobs.all());
    assert_eq!(wire.request("queueEmpty", json!({}))["result"]["empty"], false);
    git(&root, &["branch", "extra", "main"]);
    git(&root, &["config", "branch.extra.ccvcslibparent", "main"]);
    git(&root, &["config", "branch.b1.ccvcslibparent", "extra"]);
    std::fs::write(&gate, "").unwrap();
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(&format!(" job end cold-build {root_text} ")))), "{:?}", jobs.all());
    assert!(jobs.all().iter().any(|line| line.contains(&format!(" job end cold-build {root_text} failed:")) && line.contains("lineage levels")), "{:?}", jobs.all());
    let wire = RefCell::new(&mut wire);
    assert!(wait_for(|| wire.borrow_mut().request("queueEmpty", json!({}))["result"]["empty"] == true));
    assert_eq!(writer_pid(&root), None);
    assert!(!database_path(&root).exists());
    wire.borrow_mut().close();
    serving.join().unwrap();
}
