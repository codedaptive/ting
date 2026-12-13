//! Reads of a working directory, its index and its ignore rules.

use crate::Answer;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct WorkingCopyFiles {
    pub tracked: Vec<String>,
    pub nested: Vec<String>,
    pub untracked: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnRepository {
    None,
    Embedded,
    OtherWorkingCopy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IgnoreRole {
    WorkingCopyExclude,
    RepositoryExclude,
    ExcludesFile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IgnoreRuleFile {
    pub path: PathBuf,
    pub role: IgnoreRole,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathContent {
    Id(String),
    Missing,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UncommittedPath {
    pub path: Vec<u8>,
    pub content: PathContent,
}

/// Read one working directory without exposing the underlying client.
pub trait WorkingTree {
    /// Classify this directory's own repository marker without walking up.
    fn own_repository(&self) -> Answer<OwnRepository>;
    /// Find the effective hooks directory.
    fn hooks_dir(&self) -> Answer<PathBuf>;
    /// List paths changed since HEAD, including untracked files.
    fn dirty_paths(&self) -> Answer<Vec<String>>;
    /// Report whether a tracked file has changed.
    fn tracked_changes(&self) -> Answer<bool>;
    /// Preserve raw path bytes and content identities for checkpoint hashing.
    fn uncommitted_paths(&self) -> Answer<Vec<UncommittedPath>>;
    /// Separate tracked files, gitlinks and untracked files.
    fn files(&self) -> Answer<WorkingCopyFiles>;
    /// Check whether the index tracks this relative path.
    fn tracks_path(&self, path: &str) -> Answer<bool>;
    /// Report whether the index leaves paths out of the checkout.
    fn is_sparse(&self) -> Answer<bool>;
    /// List paths deliberately omitted by a sparse checkout.
    fn left_out_paths(&self) -> Answer<Vec<PathBuf>>;
    /// Check a relative or absolute path against the ignore rules.
    fn is_ignored(&self, path: &Path) -> Answer<bool>;
    /// List ignored entries, collapsing entirely ignored directories.
    fn ignored_folders(&self) -> Answer<Vec<String>>;
    /// List untracked entries, collapsing untracked directories.
    fn untracked_folders(&self) -> Answer<Vec<String>>;
    /// List the gitlinks recorded in the index.
    fn nested_repositories(&self) -> Answer<Vec<String>>;
    /// List exclude files in reading order.
    fn ignore_rule_files(&self) -> Answer<Vec<PathBuf>>;
    /// Identify which level supplied each exclude file.
    fn ignore_rule_files_by_role(&self) -> Answer<Vec<IgnoreRuleFile>>;
}
