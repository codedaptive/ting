// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{IndexCompletion, LayeredStore, Store};

use crate::support::{git, temp_tree, write};

struct StopVcs {
    git: GitVcs,
    armed: AtomicBool,
}

impl Vcs for StopVcs {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        self.git.revision(dir)
    }
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        self.git.changed_between(dir, from, to)
    }
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.git.dirty_paths(dir)
    }
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        self.git.files(dir)
    }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        self.git.is_ignored(dir, path)
    }
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.git.ignored_folders(dir)
    }
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        assert!(!self.armed.load(Ordering::SeqCst), "stop after repin");
        self.git.ignore_rule_files(dir)
    }
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.git.nested_repositories(dir)
    }
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.git.untracked_folders(dir)
    }
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.git.shared_store(dir)
    }
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        self.git.sibling_working_copies(dir)
    }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.git.working_copy_root(dir)
    }
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        self.git.revision_distance(dir, a, b)
    }
}

fn answers(store: &Store) -> Vec<String> {
    let kinds: Vec<_> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind))
        .chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        rows.extend(store.references_from_nodes(&ids, &kinds).unwrap().into_iter()
            .map(|r| format!("{:?}", UnresolvedReference { row_id: None, ..r })));
    }
    rows.sort();
    rows
}

#[test]
fn zit_stopped_repin_keeps_incomplete_mark_until_resume() {
    let tree = temp_tree("repin-after-mark");
    let root = tree.root.join("base");
    let folder = tree.root.join("layer");
    let fresh_folder = tree.root.join("fresh");
    write(&root, "src/lib.rs", "pub fn original() { missing(); }\n");
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: true, threads: 1, parallel_resolve: false, ..IndexOptions::default() };
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    git(&root, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
    let db = database_path(&folder);
    let (layer, result) = catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs, &folder, false, &options, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(!layer.own_metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap_or_default().is_empty());
    assert!(layer.own_metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().is_some());
    let old_pin = layer.own_metadata(BASE_CONTENT_REVISION_KEY).unwrap().unwrap();
    drop(layer);

    write(&root, "src/extra.rs", "pub fn extra() { original(); }\n");
    git(&root, &["add", "src/extra.rs"]);
    git(&root, &["commit", "-q", "-m", "move base"]);
    assert!(index_repo(&root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let pin = base.content_revision().unwrap().to_string();
    assert_ne!(old_pin, pin);
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&folder, &["checkout", "-q", "--detach", &head]);
    git(&root, &["worktree", "add", "-q", "--detach", fresh_folder.to_str().unwrap(), "HEAD"]);
    let raw_pin = |raw: &rusqlite::Connection| raw.query_row(
        "SELECT value FROM project_metadata WHERE key = 'base_content_revision'", [], |row| row.get::<_, String>(0)).unwrap();
    let raw = rusqlite::Connection::open(&db).unwrap();
    raw.execute_batch("CREATE TRIGGER test_stop_at_mark BEFORE INSERT ON project_metadata
        WHEN NEW.key = 'index_incomplete' BEGIN SELECT RAISE(FAIL, 'stop at mark'); END;").unwrap();
    drop(raw);
    assert!(catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs, &folder, false, &options, &mut |_| {}, None).is_err());
    let raw = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(raw_pin(&raw), old_pin, "the pin moved before the incomplete mark");
    raw.execute_batch("DROP TRIGGER test_stop_at_mark;").unwrap();
    drop(raw);
    let stop =StopVcs { git: GitVcs::default(), armed: AtomicBool::new(false) };
    stop.armed.store(true, Ordering::SeqCst);
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
            &stop, &folder, false, &options, &mut |_| {}, None)
    }));
    assert!(interrupted.is_err(), "stop did not happen");
    let layer = LayeredStore::open_reader(&db, Box::new(Store::open_reader(base.path()).unwrap())).unwrap().into_store();
    assert_eq!(layer.own_metadata(BASE_CONTENT_REVISION_KEY).unwrap().as_deref(), Some(pin.as_str()));
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Incomplete);
    drop(layer);

    let (layer, result) = catch_up_overlay(&db, Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs, &folder, false, &options, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete);
    let (fresh, result) = catch_up_overlay(&database_path(&fresh_folder), Box::new(Store::open_reader(base.path()).unwrap()),
        &vcs, &fresh_folder, false, &options, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success && !r.cancelled));
    assert_eq!(fresh.own_completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(answers(&layer), answers(&fresh));
}
