// codechi:test rit
use std::{fmt::Debug, fs, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};

use ::repo_state::detect_worktree_index_mismatch;
use ::repo_state::git_common_dir;
use ::repo_state::git_worktree_root;
use ::repo_state::list_git_worktrees;
use ::repo_state::nested_repository_below;
use ::repo_state::ChangedPath;
use ::repo_state::GitVcs;
use ::repo_state::IgnoreRuleFile;
use ::repo_state::Lineage;
use ::repo_state::Revision;
use ::repo_state::SiblingWorkingCopy;
use ::repo_state::Vcs;
use ::repo_state::VcsError;
use ::repo_state::WorkingCopyFiles;
use ::vcs::TreeEntry;

use crate::support::{git, temp_tree, write};

#[test]
fn lists_worktrees_with_heads_and_common_dirs() {
    let tree = temp_tree("worktree-real");
    let main = tree.root.join("main");
    fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    for n in 1..=3 {
        write(&main, "a.rs", &format!("fn a() {{ {n} }}"));
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", &format!("c{n}")]);
    }
    git(&main, &["worktree", "add", "-q", "--detach", "../near", "HEAD~1"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../far", "HEAD~2"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../new", "HEAD"]);
    let entries = list_git_worktrees(&GitVcs::default(), &main).unwrap();
    let paths: Vec<_> = entries.iter().map(|e| e.path.clone()).collect();
    assert_eq!(paths, [main.clone(), tree.root.join("far"), tree.root.join("near"), tree.root.join("new")]);
    assert!(entries.iter().all(|e| e.head.as_ref().is_some_and(|h| h.len() == 40)));
    assert_eq!(git_common_dir(&GitVcs::default(), &tree.root.join("new")), Some(main.join(".git")));
    assert_eq!(git_worktree_root(&GitVcs::default(), &tree.root.join("near")), Some(tree.root.join("near")));
}

#[test]
fn a_borrowed_index_is_flagged_and_a_nested_clone_is_not() {
    println!("[worktree_real trace] env before fixture: {}", git_env_presence());
    let tree = temp_tree("worktree-borrowed");
    let main = tree.root.clone();
    git(&main, &["init", "-q"]);
    write(&main, "a.rs", "fn a() {}");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);
    git(&main, &["worktree", "add", "-q", ".claude/worktrees/x"]);
    let wt = main.join(".claude/worktrees/x");
    println!("[worktree_real trace] env after setup: {}", git_env_presence());
    let recorder = RecordingVcs::default();
    recorder.enter("borrowed_detect");
    let detected = detect_worktree_index_mismatch(&recorder, &wt, &main);
    recorder.print_trace("borrowed_detect");
    let mismatch = detected.expect("borrowed");
    assert_eq!((mismatch.worktree_root, mismatch.index_root), (wt.clone(), main.clone()));

    let clone = main.join("vendor/lib");
    fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    recorder.enter("clone_detect");
    let clone_mismatch = detect_worktree_index_mismatch(&recorder, &clone, &main);
    recorder.print_trace("clone_detect");
    assert_eq!(clone_mismatch, None);
    recorder.enter("clone_nested");
    let nested_found = nested_repository_below(&recorder, &clone.join("src/x.rs"), &main);
    recorder.print_trace("clone_nested");
    let nested = nested_found.expect("nested");
    assert_eq!(nested.rel_path, "vendor/lib");
    recorder.enter("worktree_nested");
    let worktree_nested = nested_repository_below(&recorder, &wt, &main);
    recorder.print_trace("worktree_nested");
    assert_eq!(worktree_nested, None, "a linked worktree is the same repository");
}

/// The allowlisted git variables, by name. Only whether each is set is ever reported, never its value.
const GIT_ENV_NAMES: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CEILING_DIRECTORIES",
    "GIT_DISCOVERY_ACROSS_FILESYSTEM",
    "GIT_NAMESPACE",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_SYSTEM",
    "GIT_CONFIG_NOSYSTEM",
];

/// Presence of each allowlisted name, plus separate presence flags for numbered config keys and values.
fn git_env_presence() -> String {
    let named = GIT_ENV_NAMES.iter().map(|name| format!("{name}={}", std::env::var_os(name).is_some()));
    let numbered = ["GIT_CONFIG_KEY_", "GIT_CONFIG_VALUE_"].into_iter().map(|prefix| {
        let present = std::env::vars_os().any(|(name, _)| is_numbered(&name.to_string_lossy(), prefix));
        format!("{prefix}<n>={present}")
    });
    named.chain(numbered).collect::<Vec<_>>().join(" ")
}

fn is_numbered(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Delegates each `Vcs` question exactly once to `GitVcs::default()` and keeps what was asked, what came back and how
/// long it took, under the phase label set before the call. The answer is returned unchanged, under the bound
/// `GitVcs` puts on each git read (10 s without progress, 60 s in all). Records only questions asked through this
/// wrapper, not fixture setup commands; it asks nothing extra.
#[derive(Default)]
pub(crate) struct RecordingVcs {
    phase: Mutex<&'static str>,
    calls: Mutex<Vec<CallRecord>>,
}

struct CallRecord {
    phase: &'static str,
    dir: PathBuf,
    asked: String,
    answer: String,
    elapsed: Duration,
}

impl RecordingVcs {
    pub(crate) fn count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }

    pub(crate) fn categories(&self) -> std::collections::BTreeMap<String, usize> {
        let mut counts = std::collections::BTreeMap::new();
        for call in self.calls.lock().unwrap().iter() {
            let name = call.asked.split('(').next().unwrap();
            *counts.entry(name.to_owned()).or_insert(0) += 1;
        }
        counts
    }

    fn enter(&self, phase: &'static str) {
        *self.phase.lock().unwrap() = phase;
    }

    /// Prints all calls recorded so far before the next assertion can fail. Repeated lines are cumulative
    /// trace output, not additional git executions; `call` numbers keep their identity across phase dumps.
    fn print_trace(&self, reached: &str) {
        println!("[worktree_real trace] reached {reached}");
        for (n, call) in self.calls.lock().unwrap().iter().enumerate() {
            println!(
                "[worktree_real trace] call {n} phase={} dir={} asked={} elapsed={:?} answer={}",
                call.phase,
                call.dir.display(),
                call.asked,
                call.elapsed,
                call.answer
            );
        }
    }

    /// Asks `question` of `GitVcs::default()` once and records it as `asked` in `dir`.
    fn record<T: Debug>(&self, dir: &Path, asked: String, question: impl FnOnce(&GitVcs) -> T) -> T {
        let phase = *self.phase.lock().unwrap();
        let start = Instant::now();
        let answer = question(&GitVcs::default());
        let elapsed = start.elapsed();
        let record = CallRecord { phase, dir: dir.to_path_buf(), asked, answer: format!("{answer:?}"), elapsed };
        self.calls.lock().unwrap().push(record);
        answer
    }
}

impl Vcs for RecordingVcs {
    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        self.record(dir, "lineage".into(), |vcs| vcs.lineage(dir))
    }

    fn merge_base(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<Option<Revision>, VcsError> {
        self.record(dir, format!("merge_base({a:?}, {b:?})"), |vcs| vcs.merge_base(dir, a, b))
    }

    fn is_ancestor(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<bool, VcsError> {
        self.record(dir, format!("is_ancestor({a:?}, {b:?})"), |vcs| vcs.is_ancestor(dir, a, b))
    }

    fn file_bytes_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        self.record(dir, format!("file_bytes_at_revision({revision:?}, {path:?})"), |vcs| {
            vcs.file_bytes_at_revision(dir, revision, path)
        })
    }

    fn tree_entry(&self, dir: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        self.record(dir, format!("tree_entry({tree:?}, {path:?})"), |vcs| vcs.tree_entry(dir, tree, path))
    }

    fn stored_contents(&self, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        self.record(dir, format!("stored_contents({ids:?})"), |vcs| vcs.stored_contents(dir, ids))
    }

    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        self.record(dir, "revision".into(), |vcs| vcs.revision(dir))
    }

    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        self.record(dir, format!("changed_between({from:?}, {to:?})"), |vcs| vcs.changed_between(dir, from, to))
    }

    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.record(dir, "dirty_paths".into(), |vcs| vcs.dirty_paths(dir))
    }

    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        self.record(dir, "files".into(), |vcs| vcs.files(dir))
    }

    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        self.record(dir, format!("is_ignored({path:?})"), |vcs| vcs.is_ignored(dir, path))
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.record(dir, "ignored_folders".into(), |vcs| vcs.ignored_folders(dir))
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.record(dir, "ignore_rule_files".into(), |vcs| vcs.ignore_rule_files(dir))
    }

    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        self.record(dir, "ignore_rule_files_by_role".into(), |vcs| vcs.ignore_rule_files_by_role(dir))
    }

    fn nested_repositories(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.record(dir, "nested_repositories".into(), |vcs| vcs.nested_repositories(dir))
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.record(dir, "untracked_folders".into(), |vcs| vcs.untracked_folders(dir))
    }

    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.record(dir, "shared_store".into(), |vcs| vcs.shared_store(dir))
    }

    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        self.record(dir, "sibling_working_copies".into(), |vcs| vcs.sibling_working_copies(dir))
    }

    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        self.record(dir, "working_copy_root".into(), |vcs| vcs.working_copy_root(dir))
    }

    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        self.record(dir, format!("revision_distance({a:?}, {b:?})"), |vcs| vcs.revision_distance(dir, a, b))
    }
}
