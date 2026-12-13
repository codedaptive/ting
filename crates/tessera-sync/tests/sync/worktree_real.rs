//! Worktree awareness against real git: the listing with HEADs, common dirs, a borrowed index, a nested clone, and
//! the nearest indexed sibling by real commit distance.

use std::{fmt::Debug, fs, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};

use ::repo_state_worktrees::detect_worktree_index_mismatch;
use ::repo_state_worktrees::git_common_dir;
use ::repo_state_git::git_worktree_root;
use ::repo_state_git::list_git_worktrees;
use ::repo_state_worktrees::nested_repository_below;
use ::repo_state_git::pick_nearest_indexed_sibling;
use ::repo_state_git::ChangedPath;
use ::repo_state_git::GitCommitDistance;
use ::repo_state_git::GitVcs;
use ::repo_state_git::Revision;
use ::repo_state_git::SiblingIndex;
use ::repo_state_git::SiblingWorkingCopy;
use ::repo_state_git::Vcs;
use ::repo_state_git::VcsError;
use ::repo_state_git::WorkingCopyFiles;

use crate::support::{git, temp_tree, write};

mod environment;
use environment::*;

/// Delegates each `Vcs` question exactly once to `GitVcs::default()` and keeps what was asked, what came back and how
/// long it took, under the phase label set before the call. The answer is returned unchanged, under the bound
/// `GitVcs` puts on each git read (10 s without progress, 60 s in all). Records only questions asked through this
/// wrapper, not fixture setup commands; it asks nothing extra.
#[derive(Default)]
struct RecordingVcs {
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

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.record(dir, "ignored_folders".into(), |vcs| vcs.ignored_folders(dir))
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        self.record(dir, "ignore_rule_files".into(), |vcs| vcs.ignore_rule_files(dir))
    }

    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        self.record(dir, "nested_repositories".into(), |vcs| vcs.nested_repositories(dir))
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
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

mod siblings;

pub(crate) fn cases(cases: &mut crate::Cases) {
    siblings::cases(cases);
}
