//! A real process killed after a batch leaves its index incomplete, without finishing a job.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ::index_project::{build_project_index, sync_project_index};
use ::index_types::IndexOptions;
use index_data::{IndexPhase, IndexProgress};
use ::store_location::database_path;
use ::store_types::IndexCompletion;
use ::store_handle::Store;

use crate::builder_process_support::wait_until;
use crate::support::{temp_tree, write};
use crate::test_child::TestChild;

fn options() -> IndexOptions<'static> {
    IndexOptions { threads: 1, files_per_batch: 1, resolve: false, ..IndexOptions::default() }
}

fn fixture(root: &Path, prefix: &str) {
    for n in 0..8 {
        write(root, &format!("file{n}.rs"), &format!("pub fn {prefix}_{n}() {{}}\n"));
    }
}

fn kill_during_job(root: &Path, job: &str) {
    let db = database_path(root);
    let sentinel = root.parent().unwrap().join("parked");
    let mut child = TestChild(Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "freshness_killed_jobs::killed_cold_build_leaves_incomplete_index", "--nocapture", "-q", "--test-threads=1"])
        .env("CCTING_KILLED_JOB_ROOT", root)
        .env("CCTING_KILLED_JOB_DB", &db)
        .env("CCTING_KILLED_JOB_SENTINEL", &sentinel)
        .env("CCTING_KILLED_JOB_KIND", job)
        .spawn().unwrap());
    assert!(wait_until(|| sentinel.exists()), "{job}: child did not reach its first stored batch");
    child.0.kill().unwrap();
    assert!(!child.0.wait().unwrap().success());
}

#[test]
fn killed_cold_build_leaves_incomplete_index() {
    if std::env::var_os("CCTING_KILLED_JOB_ROOT").is_some() {
        return child_index_job();
    }
    let tree = temp_tree("killed-cold-build");
    let root = tree.root.join("repo");
    fixture(&root, "cold");
    kill_during_job(&root, "build");
    let store = Store::open_reader(&database_path(&root)).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), 0);
    assert_eq!(store.all_files().unwrap().len(), 1);
}

#[test]
fn zit_done15_killed_sync_leaves_incomplete_index() {
    let tree = temp_tree("killed-sync");
    let root = tree.root.join("repo");
    fixture(&root, "old");
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let before = Store::open_reader(&db).unwrap().write_count().unwrap();
    assert_eq!(before, 1);
    fixture(&root, "new");
    kill_during_job(&root, "sync");
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), before);
    assert_eq!(store.all_files().unwrap().iter().filter(|file| {
        store.nodes_by_file(&file.path).unwrap().iter().any(|node| node.name.starts_with("new_"))
    }).count(), 1);
}

/// The cold build and sync both park after one stored batch in this subprocess.
fn child_index_job() {
    let root = std::path::PathBuf::from(std::env::var_os("CCTING_KILLED_JOB_ROOT").unwrap());
    let db = std::path::PathBuf::from(std::env::var_os("CCTING_KILLED_JOB_DB").unwrap());
    let sentinel = std::path::PathBuf::from(std::env::var_os("CCTING_KILLED_JOB_SENTINEL").unwrap());
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Storing && p.current == 1 && p.current < p.total {
            std::fs::write(&sentinel, b"stored").unwrap();
            loop { std::thread::sleep(Duration::from_secs(1)); }
        }
    };
    match std::env::var("CCTING_KILLED_JOB_KIND").unwrap().as_str() {
        "build" => { build_project_index(&root, &db, &options(), Duration::ZERO, &mut progress, None).unwrap(); }
        "sync" => { sync_project_index(&root, &db, &options(), Duration::ZERO, &mut progress, None).unwrap(); }
        job => panic!("unknown job {job}"),
    }
    panic!("job finished without reaching a stored batch");
}
