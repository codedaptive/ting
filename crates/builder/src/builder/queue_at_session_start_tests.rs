// codechi:test zit
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use super::builder_test_support::idle_shared_with;
use super::hold_key::HoldKey;
use super::queue_at_session_start::queue_at_session_start;
use super::SessionStartQueued::{ColdBuild, Layer, Nothing};
use crate::JobKind;
use ::repo_state::git::temp_dir;
use ::store::location::database_path;
use ::store::Store;

const UNBORN: &[&[&str]] = &[&["init", "-q", "-b", "main"]];
const ONE_LEVEL: &[&[&str]] = &[
    &["init", "-q", "-b", "main"],
    &["config", "ccvcslib.trunk", "main"],
    &["commit", "-q", "--allow-empty", "-m", "base"],
];
const CHILD: &[&[&str]] = &[
    &["init", "-q", "-b", "main"],
    &["config", "ccvcslib.trunk", "main"],
    &["commit", "-q", "--allow-empty", "-m", "base"],
    &["checkout", "-q", "-b", "child"],
    &["config", "branch.child.ccvcslibparent", "main"],
];

fn git(root: &Path, commands: &[&[&str]]) {
    for args in commands {
        let status = Command::new("git")
            .current_dir(root)
            .env("HOME", root)
            .env("XDG_CONFIG_HOME", root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid"])
            .args(*args)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }
}

#[test]
fn zit_a_session_start_queues_by_the_folders_lineage_alone() {
    for (name, commands, expected) in [
        ("flat", &[][..], None),
        ("unborn", UNBORN, Some(JobKind::ColdBuild)),
        ("one-level", ONE_LEVEL, Some(JobKind::ColdBuild)),
        ("subfolder", ONE_LEVEL, Some(JobKind::ColdBuild)),
        ("child", CHILD, Some(JobKind::Open)),
        ("building", ONE_LEVEL, None),
        ("indexed", ONE_LEVEL, None),
        ("disabled", ONE_LEVEL, None),
        ("stopping", ONE_LEVEL, None),
        ("missing", ONE_LEVEL, None),
    ] {
        let target = temp_dir(&format!("session-{name}"));
        std::fs::create_dir(target.join("src")).unwrap();
        git(&target, commands);
        let root = std::fs::canonicalize(&*target).unwrap().to_string_lossy().into_owned();
        let (shared, _recorded) = idle_shared_with(name, |opts| {
            opts.env = Arc::new(move |key| (name == "disabled" && key == "CCTING_NO_AUTO_SEED").then(|| "1".into()));
        });
        if name == "building" {
            shared.lock().building.insert(HoldKey::of(&target, None));
        }
        if name == "indexed" {
            Store::open_writer(&database_path(&target)).unwrap()
                .finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        }
        shared.lock().stopping = name == "stopping";
        let path = match name {
            "missing" => target.join("missing"),
            "subfolder" => target.join("src"),
            _ => target.to_path_buf(),
        };
        let answer = match expected {
            Some(JobKind::Open) => Layer { root: root.clone() },
            Some(_) => ColdBuild { root: root.clone() },
            None => Nothing,
        };
        assert_eq!(queue_at_session_start(&shared, &path.to_string_lossy(), None), answer, "{name}");
        let waiting = shared.lock().queue.state().waiting;
        let jobs: Vec<_> = waiting.into_iter().map(|job| (job.kind, job.root)).collect();
        assert_eq!(jobs, expected.map(|kind| (kind, root)).into_iter().collect::<Vec<_>>(), "{name}");
    }
}
