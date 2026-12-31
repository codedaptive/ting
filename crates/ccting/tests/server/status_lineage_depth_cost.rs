// codechi:test zit
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::fixture::{git, TempDir};
use ::server_core::anchor::status_lineage_read_of;
use ::server_core::projects::StatusLineageRead;
use ::store::registry::RegistryState;
use ::vcs::{
    ChangedPath, Changes, ChangesSince, GitVcs, IgnoreRuleFile, Lineage, OwnRepository, Revision,
    RevisionEntry, RevisionEntryKind, SiblingWorkingCopy, TrackedEntry, UncommittedPath, Vcs,
    VcsError, WorkingCopyFiles, WorktreeLink,
};

#[derive(Default)]
struct CountingVcs {
    inner: GitVcs,
    counts: Mutex<BTreeMap<&'static str, usize>>,
}

macro_rules! delegate {
    ($(fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        $(fn $name(&self, $($arg: $ty),*) -> $ret {
            *self.counts.lock().unwrap().entry(stringify!($name)).or_default() += 1;
            self.inner.$name($($arg),*)
        })*
    };
}

impl Vcs for CountingVcs {
    delegate! {
        fn revision(dir: &Path) -> Result<Revision, VcsError>;
        fn resolve_revision(dir: &Path, name: &str) -> Result<Option<Revision>, VcsError>;
        fn changed_between(dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError>;
        fn changes(dir: &Path, since: &ChangesSince) -> Result<Option<Changes>, VcsError>;
        fn dirty_paths(dir: &Path) -> Result<Vec<String>, VcsError>;
        fn tracked_changes(dir: &Path) -> Result<bool, VcsError>;
        fn files(dir: &Path) -> Result<WorkingCopyFiles, VcsError>;
        fn is_ignored(dir: &Path, path: &Path) -> Result<bool, VcsError>;
        fn ignored_folders(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn ignore_rule_files(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn nested_repositories(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn own_repository(dir: &Path) -> Result<OwnRepository, VcsError>;
        fn untracked_folders(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn shared_store(dir: &Path) -> Result<PathBuf, VcsError>;
        fn sibling_working_copies(dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError>;
        fn working_copy_root(dir: &Path) -> Result<PathBuf, VcsError>;
        fn revision_distance(dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError>;
        fn common_ancestor(dir: &Path, name: &str) -> Result<Option<Revision>, VcsError>;
        fn mid_rewrite(dir: &Path) -> Result<bool, VcsError>;
        fn uncommitted_paths(dir: &Path) -> Result<Vec<UncommittedPath>, VcsError>;
        fn file_at_revision(dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError>;
        fn files_at_revision(dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError>;
        fn stored_contents(dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError>;
        fn stored_contents_up_to(dir: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError>;
        fn stored_file_size(dir: &Path, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError>;
        fn tracked_entries(dir: &Path) -> Result<Vec<TrackedEntry>, VcsError>;
        fn file_bytes_at_revision(dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError>;
        fn make_working_copy_at(dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError>;
        fn uncommitted_diff(dir: &Path) -> Result<Vec<u8>, VcsError>;
        fn make_repository(dir: &Path) -> Result<(), VcsError>;
        fn record_nested_repository(dir: &Path, path: &str, revision: &Revision) -> Result<(), VcsError>;
        fn track_paths_with_kinds(dir: &Path, paths: &[(String, RevisionEntryKind)]) -> Result<(), VcsError>;
        fn copy_repository_at(dir: &Path, revision: &Revision, into: &Path) -> Result<(), VcsError>;
        fn untracked_entries(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn working_tree_diff(dir: &Path, base: &Revision) -> Result<Vec<u8>, VcsError>;
        fn stage_all(dir: &Path) -> Result<(), VcsError>;
        fn commit_index(dir: &Path, name: &str, email: &str, message: &str) -> Result<Revision, VcsError>;
        fn ref_value(dir: &Path, name: &str) -> Result<Option<Revision>, VcsError>;
        fn is_valid_ref_name(dir: &Path, name: &str) -> Result<bool, VcsError>;
        fn own_store(dir: &Path) -> Result<PathBuf, VcsError>;
        fn partial_paths(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn commits_between(dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError>;
        fn first_parent_line(dir: &Path, base: &Revision, tip: &Revision) -> Result<Vec<Revision>, VcsError>;
        fn merge_base(dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError>;
        fn is_ancestor(dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError>;
        fn change_identity(dir: &Path, commit: &Revision) -> Result<Option<String>, VcsError>;
        fn message_trailers(dir: &Path, message: &str) -> Result<Vec<(String, String)>, VcsError>;
        fn remote_push_urls(dir: &Path, remote: &str) -> Result<Vec<String>, VcsError>;
        fn bytes_only_reached_by(dir: &Path, refs: &[String]) -> Result<u64, VcsError>;
        fn can_replay(dir: &Path) -> Result<bool, VcsError>;
        fn message_with_trailers(dir: &Path, message: &str, trailers: &[(String, String)]) -> Result<String, VcsError>;
        fn set_index(dir: &Path, tree: &Revision) -> Result<(), VcsError>;
        fn write_paths_from(dir: &Path, tree: &Revision, paths: &[String]) -> Result<(), VcsError>;
        fn make_empty_working_copy(dir: &Path, into: &Path, revision: &Revision, branch: Option<&str>) -> Result<(), VcsError>;
        fn fill_working_copy(dir: &Path) -> Result<(), VcsError>;
        fn choose_paths(dir: &Path, paths: &[String]) -> Result<(), VcsError>;
        fn add_paths(dir: &Path, paths: &[String]) -> Result<(), VcsError>;
        fn remove_working_copy(dir: &Path, copy: &Path, even_with_changes: bool) -> Result<(), VcsError>;
        fn pack_store(dir: &Path) -> Result<(), VcsError>;
        fn write_blob(dir: &Path, bytes: &[u8]) -> Result<Revision, VcsError>;
        fn is_sparse(dir: &Path) -> Result<bool, VcsError>;
        fn tracks_path(dir: &Path, path: &str) -> Result<bool, VcsError>;
        fn ignore_rule_files_by_role(dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError>;
        fn worktree_link(dir: &Path) -> Result<WorktreeLink, VcsError>;
        fn folder_ignored_files(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn sparse_leaves_out(dir: &Path, path: &str) -> Result<bool, VcsError>;
        fn sparse_off(dir: &Path) -> Result<(), VcsError>;
        fn head_watch_paths(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn uncommitted_diff_as_stored(dir: &Path) -> Result<Vec<u8>, VcsError>;
        fn folder_ignored_folders(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn lineage(dir: &Path) -> Result<Lineage, VcsError>;
        fn lineage_along(dir: &Path, above: &[&str]) -> Result<Lineage, VcsError>;
        fn lineage_watch_paths(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
        fn sparse_watch_paths(dir: &Path) -> Result<Vec<PathBuf>, VcsError>;
    }
}

#[test]
fn zit_status_lineage_vcs_calls_do_not_grow_with_stack_depth() {
    let state = RegistryState {
        graphs: vec![],
        branches: vec![],
        own_layers: vec![],
        jobs: vec![],
        rebuilt_at: None,
        leases: vec![],
    };
    let mut fixed_counts = Vec::new();
    for (depth, rows_expected, bytes_limit, bases_expected) in [(3, 2, 4, 1), (5, 4, 8, 3)] {
        let stack = TempDir::new("status-lineage-depth-cost");
        git(&stack.path, &["init", "-q", "-b", "main"]);
        git(&stack.path, &["config", "ccvcslib.trunk", "main"]);
        std::fs::write(stack.path.join("main.rs"), "pub fn main_marker() {}\n").unwrap();
        git(&stack.path, &["add", "."]);
        git(&stack.path, &["commit", "-q", "-m", "main"]);
        let mut parent = "main".to_owned();
        for level in 1..depth {
            let branch = format!("level{level}");
            git(&stack.path, &["checkout", "-q", "-b", &branch]);
            git(&stack.path, &["config", &format!("branch.{branch}.ccvcslibparent"), &parent]);
            std::fs::write(stack.path.join(format!("{branch}.rs")), format!("pub fn {branch}() {{}}\n")).unwrap();
            git(&stack.path, &["add", "."]);
            git(&stack.path, &["commit", "-q", "-m", &branch]);
            parent = branch;
        }
        let vcs = CountingVcs::default();
        let read = status_lineage_read_of(&vcs, Some(&state), &stack.path, None);
        let plain = status_lineage_read_of(&GitVcs::default(), Some(&state), &stack.path, None);
        let mut counts = vcs.counts.lock().unwrap().clone();
        assert_eq!(read, plain, "depth {depth}, counts {counts:?}");
        match read {
            StatusLineageRead::Read(rows) => assert_eq!(rows.len(), rows_expected, "depth {depth}, counts {counts:?}"),
            other => panic!("depth {depth}: expected Read, got {other:?}, counts {counts:?}"),
        }
        assert_eq!(counts.get("file_bytes_at_revision").copied().unwrap_or(0), bytes_limit, "depth {depth}, counts {counts:?}");
        assert_eq!(counts.get("merge_base").copied().unwrap_or(0), bases_expected, "depth {depth}, counts {counts:?}");
        counts.remove("file_bytes_at_revision");
        counts.remove("merge_base");
        fixed_counts.push(counts);
    }
    assert_eq!(fixed_counts[0], fixed_counts[1], "depth 3 versus 5 Vcs method counts");
}
