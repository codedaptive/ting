// codechi:test zit

use std::path::{Path, PathBuf};

use ::index::overlay::{catch_up_overlay, OverlayError};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::{has_no_chain, ChangedPath, GitVcs, IgnoreRuleFile, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::source_files::{hash_content, indexed_text, BoundedSource, SourceStat};
use ::store::Store;

use crate::support::{git, options, temp_tree, write};

struct SparseFailure(GitVcs);

impl Vcs for SparseFailure {
    fn is_sparse(&self, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Failed("sparse failed".into())) }
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> { self.0.revision(dir) }
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> { self.0.changed_between(dir, from, to) }
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> { self.0.dirty_paths(dir) }
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> { self.0.files(dir) }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> { self.0.is_ignored(dir, path) }
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> { self.0.ignored_folders(dir) }
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> { self.0.ignore_rule_files(dir) }
    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> { self.0.ignore_rule_files_by_role(dir) }
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> { self.0.nested_repositories(dir) }
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> { self.0.untracked_folders(dir) }
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> { self.0.shared_store(dir) }
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { self.0.sibling_working_copies(dir) }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> { self.0.working_copy_root(dir) }
    fn revision_distance(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<u64, VcsError> { self.0.revision_distance(dir, from, to) }
}

fn head_hash(vcs: &GitVcs, root: &Path) -> String {
    let head = vcs.revision(root).unwrap();
    let bytes = vcs.file_bytes_at_revision(root, &head, "outside/b.rs").unwrap().unwrap();
    let source = BoundedSource {
        stat: SourceStat { size: bytes.len().try_into().unwrap(), modified_at: 0 },
        bytes: Some(bytes),
    };
    hash_content(&indexed_text("outside/b.rs", &source).unwrap())
}

fn check_rows(layer: &Store, stage: &str, expected_hash: &str, later: bool, failures: &mut Vec<String>) {
    let changed = layer.file_by_path("outside/b.rs").unwrap().map(|record| record.content_hash);
    let rows = [
        ("changed HEAD hash", changed.as_deref() == Some(expected_hash), format!("{changed:?}")),
        ("first added path", layer.file_by_path("outside/new.rs").unwrap().is_some(), String::new()),
        ("first deleted path", layer.file_by_path("outside/gone.rs").unwrap().is_none(), String::new()),
    ];
    for (name, passed, actual) in rows {
        if passed {
            eprintln!("PASS: {stage}: {name}");
        } else {
            failures.push(format!("{stage}: {name}, actual {actual}"));
        }
    }
    if later {
        for (name, passed) in [
            ("second added path", layer.file_by_path("outside/next.rs").unwrap().is_some()),
            ("second deleted path", layer.file_by_path("outside/later.rs").unwrap().is_none()),
        ] {
            if passed {
                eprintln!("PASS: {stage}: {name}");
            } else {
                failures.push(format!("{stage}: {name}"));
            }
        }
    }
}

fn exercise(linked: bool, sparse_failure: bool) {
    let tree = temp_tree(if linked { "own-left-out-wuji" } else { "own-left-out-git" });
    let main = tree.root.join("main");
    for (path, text) in [
        ("inside/a.rs", "pub fn inside() {}\n"),
        ("outside/b.rs", "pub fn main_b() {}\n"),
        ("outside/gone.rs", "pub fn gone() {}\n"),
        ("outside/later.rs", "pub fn later() {}\n"),
    ] {
        write(&main, path, text);
    }
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["config", "ccvcslib.trunk", "main"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "main"]);
    let vcs = GitVcs::default();
    let main_hash = head_hash(&vcs, &main);
    let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
    assert!(index_repo(&main, &base, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(base.file_by_path("outside/b.rs").unwrap().unwrap().content_hash, main_hash);
    for path in ["outside/gone.rs", "outside/later.rs"] {
        assert!(base.file_by_path(path).unwrap().is_some(), "main must hold {path}");
    }

    let root = if linked {
        let root = tree.root.join("layer");
        git(&main, &["worktree", "add", "-q", "-b", "layer", root.to_str().unwrap(), "main"]);
        git(&main, &["config", "branch.layer.ccvcslibparent", "main"]);
        root
    } else {
        git(&main, &["checkout", "-q", "-b", "feature"]);
        git(&main, &["config", "branch.feature.ccvcslibparent", "main"]);
        main.clone()
    };
    assert_eq!(has_no_chain(&vcs, &root).unwrap(), false);
    write(&root, "outside/b.rs", "pub fn first_head_b() {}\n");
    write(&root, "outside/new.rs", "pub fn first_added() {}\n");
    git(&root, &["rm", "-q", "outside/gone.rs"]);
    git(&root, &["add", "outside/b.rs", "outside/new.rs"]);
    git(&root, &["commit", "-q", "-m", "first changes"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    for path in ["outside/b.rs", "outside/new.rs", "outside/gone.rs", "outside/later.rs"] {
        assert!(!root.join(path).exists(), "{path} must be outside the cone");
    }

    let mut failures = Vec::new();
    let layer_path = tree.root.join("layer.db");
    let open_base = || Ok(Box::new(Store::open_reader(base.path()).unwrap()) as Box<dyn ::store::OverlayBase>);
    let first_hash = head_hash(&vcs, &root);
    assert_ne!(first_hash, main_hash, "first HEAD must differ from main");
    let (layer, built) = catch_up_overlay(&layer_path, &open_base, &vcs, &root, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(built.is_some_and(|result| result.success), "own-layer build must succeed");
    check_rows(&layer, "build", &first_hash, false, &mut failures);
    drop(layer);

    write(&root, "outside/b.rs", "pub fn second_head_b() {}\n");
    write(&root, "outside/next.rs", "pub fn second_added() {}\n");
    git(&root, &["rm", "-q", "--sparse", "outside/later.rs"]);
    git(&root, &["add", "--sparse", "outside/b.rs", "outside/next.rs"]);
    git(&root, &["commit", "-q", "-m", "second changes"]);
    git(&root, &["sparse-checkout", "reapply"]);
    for path in ["outside/b.rs", "outside/new.rs", "outside/gone.rs", "outside/later.rs", "outside/next.rs"] {
        assert!(!root.join(path).exists(), "{path} must remain outside the cone");
    }
    let second_hash = head_hash(&vcs, &root);
    assert_ne!(second_hash, main_hash, "second HEAD must differ from main");
    assert_ne!(second_hash, first_hash, "catch-up must see a new HEAD");
    if sparse_failure {
        let failing_vcs = SparseFailure(GitVcs::default());
        let result = catch_up_overlay(&layer_path, &open_base, &failing_vcs, &root, &options(&vcs), &mut |_| {}, None);
        assert!(matches!(result, Err(OverlayError::Vcs(VcsError::Failed(message))) if message == "sparse failed".into()));
        return;
    }
    let (layer, caught_up) = catch_up_overlay(&layer_path, &open_base, &vcs, &root, &options(&vcs), &mut |_| {}, None).unwrap();
    if !caught_up.is_some_and(|result| result.success) {
        failures.push("catch-up did not run successfully".into());
    }
    check_rows(&layer, "catch-up", &second_hash, true, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_git_sparse_own_layer_build_and_catch_up_use_head_for_left_out_changes() {
    exercise(false, false);
}

#[test]
fn zit_wuji_own_layer_build_and_catch_up_use_head_for_left_out_changes() {
    exercise(true, false);
}

#[test]
fn zit_catch_up_returns_sparse_failure_for_reusable_current_layer() {
    exercise(false, true);
}
