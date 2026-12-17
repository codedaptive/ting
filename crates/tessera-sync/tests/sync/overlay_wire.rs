//! Overlay catch-up and builder wiring over real repositories and stores.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ::builder_registry::{register_project_over, RegisterOptions};
use index_data::ProjectKind;
use ::builder_layers::read_layer_currency;
use ::builder_protocol::EnsureOutcome;
use ::builder_process_client::LayerReadiness;
use ::index_overlay::{build_overlay, catch_up_overlay, sync_base, OverlayCurrency, OverlayError, FOLD_IN_KEY, LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use ::index_build::index_repo;
use ::index_status::read_index_build_facts;
use {index_types::IndexOptions, index_data::{IndexPhase, IndexProgress}};
use ::index_search::NoSearchSink;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{GitVcs, Revision};
use ::shared_model::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store_location::database_path;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use graph_data::{DEFAULT_INDEX_DIR, StoreBatch};

use crate::builder_process_support::{client_options, BUILDER_NO_WATCH};
use crate::builder_service_support::in_process;
use crate::support::{git, snapshot, temp_tree, write, TempTree};
use crate::test_client::TestClient;

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

struct Fixture {
    _tree: TempTree,
    state: PathBuf,
    base_root: PathBuf,
    worktree: PathBuf,
    base: Store,
    commit: String,
}

impl Fixture {
    fn new(name: &str, record_git: bool) -> Self {
        Self::with_index(name, record_git, true)
    }

    fn with_index(name: &str, record_git: bool, indexed: bool) -> Self {
        Self::with_calls(name, record_git, indexed, false)
    }

    fn with_calls(name: &str, record_git: bool, indexed: bool, calls: bool) -> Self {
        Self::with_base_files(name, record_git, indexed, calls, &[])
    }

    fn with_base_files(name: &str, record_git: bool, indexed: bool, calls: bool, extra: &[(&str, &str)]) -> Self {
        let tree = temp_tree(name);
        let base_root = tree.root.join("base");
        for (path, body) in [("edit.rs", "pub fn edit() {}\n"), ("delete.rs", "pub fn delete() {}\n"),
            ("dirty.rs", "pub fn dirty() {}\n"), ("keep.rs", "pub fn keep() {}\n")] {
            write(&base_root, path, body);
        }
        if calls {
            write(&base_root, "src/lib.rs", "#[path = \"../dirty.rs\"] mod dirty;\n#[path = \"../edit.rs\"] mod edit;\n#[path = \"../keep.rs\"] mod keep;\n");
            write(&base_root, "keep.rs", "use crate::dirty::dirty;\npub fn keep() { dirty(); }\n");
        }
        for (path, body) in extra {
            write(&base_root, path, body);
        }
        git(&base_root, &["init", "-q"]);
        write(&base_root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        git(&base_root, &["add", "."]);
        git(&base_root, &["commit", "-q", "-m", "base"]);
        let commit = git(&base_root, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let base = Store::open_writer(&database_path(&base_root)).unwrap();
        let opts = IndexOptions { git: if record_git { Some(&vcs) } else { None }, resolve: calls, ..options(&vcs) };
        if indexed {
            assert!(index_repo(&base_root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        } else {
            base.set_metadata(INDEXED_AT_COMMIT_KEY, &commit, 1_000).unwrap();
        }
        let worktree = tree.root.join("worktree");
        git(&base_root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
        let state = tree.root.join("state");
        register_project_over(&state, &worktree, &RegisterOptions {
            base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
        }, &vcs).unwrap();
        Self { _tree: tree, state, base_root, worktree, base, commit }
    }

    fn change_worktree(&self) {
        land(&self.worktree);
        write(&self.worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
    }

    fn base_reader(&self) -> Box<Store> {
        Box::new(Store::open_reader(self.base.path()).unwrap())
    }

    fn interrupted(&self) {
        let vcs = GitVcs::default();
        let layer = LayeredStore::create(&database_path(&self.worktree), self.base_reader()).unwrap();
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let (handle, result) = build_overlay(layer, self.base.content_revision().unwrap(), &vcs, &self.worktree,
            &Revision(self.commit.clone()), &options(&vcs), &mut progress, Some(&cancel)).unwrap();
        assert!(result.cancelled && cancel.load(Ordering::SeqCst));
        assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
    }
}

fn land(root: &Path) -> String {
    write(root, "edit.rs", "pub fn edited() {}\n");
    write(root, "add.rs", "pub fn added() {}\n");
    std::fs::remove_file(root.join("delete.rs")).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "land"]);
    git(root, &["rev-parse", "HEAD"])
}

mod unsettled;
use unsettled::*;
mod base;
use base::*;
mod cancellation;
use cancellation::*;
mod comparison;
use comparison::*;
mod currency;
mod readers;
mod graph;

pub(crate) fn cases(cases: &mut crate::Cases) {
    currency::cases(cases);
    readers::cases(cases);
    unsettled_base_cases(cases);
}

pub(crate) fn catch_up(cases: &mut crate::Cases) {
    graph::cases(cases);
    base_sync_cases(cases);
    moving_base_cases(cases);
    cancelled_catch_up_cases(cases);
}
