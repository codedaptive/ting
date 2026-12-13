//! Sync integration tests for seeding from a sibling worktree.

use std::{collections::BTreeMap, path::{Path, PathBuf}, process::Command, sync::{mpsc, Arc, Mutex}, time::Duration};
use ::repo_state_git::git::temp_dir;
use serde_json::json;
use ::store_location::{database_path, index_dir, is_initialized};
use ::store_schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use ::store_kit::StoreError;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::builder_service::BuilderService;
use ::builder_protocol::SeedOutcome;
use ::builder_registry::{registered_project_of, PROJECT_FLAG_SEEDED};
use ::builder_seed::{seed_from_sibling, SeedError};

use crate::builder_service_support::{in_process, in_process_with, options, JobLines};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_child::TestChild;

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    write(&source, "file.rs", "fn fixture() {}\n");
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
    (tree, source, target)
}

fn index(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    store.set_metadata("fixture", "value", 1).unwrap();
    store.close().unwrap();
    assert!(is_initialized(root));
}

fn abandoned(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    store.set_metadata(::index_status::INDEX_STATE_KEY, "indexing", 1).unwrap();
    store.set_metadata("fixture", "abandoned", 1).unwrap();
    store.close().unwrap();
    let lock = ::host_lock::writer::writer_pid_path(root, ::host_lock::writer::REBUILD_LOCK_FILE);
    std::fs::write(lock, json!({ "pid": ::shared::test_pids::dead_pid(), "mode": "rebuild" }).to_string()).unwrap();
}

fn metadata(root: &Path, key: &str) -> Option<String> {
    Store::open_reader(&database_path(root)).unwrap().metadata(key).unwrap()
}

fn no_seed_or_cold_build(jobs: &JobLines) {
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ") || line.contains(" job start cold-build ")));
}

fn snapshot(dir: &Path) -> BTreeMap<std::ffi::OsString, Vec<u8>> {
    std::fs::read_dir(dir).unwrap().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect()
}

mod sensitive;
mod policy;
mod copies;
mod abandoned;
mod wire;
mod cleanup;

pub(crate) fn cases(cases: &mut crate::Cases) {
    policy::cases(cases);
    copies::cases(cases);
    abandoned::schemaless(cases);
    wire::cases(cases);
    wire::failure(cases);
}

pub(crate) fn eligibility(cases: &mut crate::Cases) {
    sensitive::cases(cases);
    copies::overlay_siblings(cases);
    abandoned::cases(cases);
    wire::ineligible(cases);
    cleanup::cases(cases);
}
