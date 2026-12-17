//! Operations on a project tree. Paths passed to reads include the project root.

use shared_model::Language;
use source_data::{BoundedSource, ScanSkipStats, SourceStat};
use shared_model::ScanConfig;
use std::collections::HashMap;
use std::io;
use std::path::Path;

/// Resolve paths and read regular files with or without the indexing limit.
pub trait SourceRead {
    /// Return size and modification time, rejecting directories.
    fn stat(&self, path: &Path) -> io::Result<SourceStat>;

    /// Whether the target exists, following symbolic links and accepting directories.
    fn exists(&self, path: &Path) -> bool;

    /// True only when the entry is gone, including a parent replaced by a file. A dangling link still exists.
    fn entry_missing(&self, path: &Path) -> bool;

    /// Resolve an existing path under the root. Reject lexical escapes and links outside it.
    fn path_within_root(&self, root: &Path, file: &str) -> Option<std::path::PathBuf>;

    /// Read all bytes of a regular file, even above the indexing limit.
    fn read_unbounded_source(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// Return metadata and raw bytes up to the inclusive size limit.
    fn read_bounded_source(&self, path: &Path) -> io::Result<BoundedSource>;
}

/// Load validated project settings. Missing or malformed settings use defaults.
pub trait SourceSettings {
    /// Return the scan patterns, extension overrides and index folder for this root.
    fn load_scan_config(&self, root: &Path) -> ScanConfig;

    /// Return the ordered, trimmed patterns used to lower search priority.
    fn load_deprioritize_patterns(&self, root: &Path) -> Vec<String>;
}

/// Classify files using both the supplied text and markers in the project.
pub trait SourceLanguage {
    /// Decide whether discovery accepts a name, including templates in marked themes.
    fn is_source_file(&self, root: &Path, relative: &str, overrides: Option<&HashMap<String, Language>>) -> bool;

    /// Recognize theme templates before falling back to name and content detection.
    fn detect_language(
        &self,
        root: &Path,
        relative: &str,
        source: Option<&str>,
        overrides: Option<&HashMap<String, Language>>,
    ) -> Language;
}

/// Discover supported sources under a project root.
pub trait SourceDiscovery {
    /// Return slash-separated relative names. Report accepted paths and add to any supplied counts.
    fn scan_directory_with_options(
        &self,
        root: &Path,
        config: &ScanConfig,
        progress: Option<&mut dyn FnMut(usize, &str)>,
        stats: Option<&mut ScanSkipStats>,
    ) -> Vec<String>;

    /// List sources without collecting statistics or reporting progress.
    fn scan_directory(&self, root: &Path, config: &ScanConfig) -> Vec<String> {
        self.scan_directory_with_options(root, config, None, None)
    }
}

/// Explain whether a particular path belongs in the index.
pub trait SourceScope {
    /// Accept absolute paths under the root or paths relative to it, and explain any rejection.
    fn would_index(&self, root: &Path, path: &Path, config: &ScanConfig) -> source_data::IndexAnswer;
}

/// A reusable snapshot of the ignore rules for slash-separated project paths.
pub type IgnoreMatcher = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// Build predicates for callers that check many paths against the same rules.
pub trait SourceIgnore {
    /// Combine the built-in rules with the root's ignore files.
    fn build_default_ignore(&self, root: &Path) -> IgnoreMatcher;

    /// Apply explicit excludes, includes and the rules of each embedded repository.
    fn build_scope_ignore(
        &self,
        root: &Path,
        config: &ScanConfig,
        embedded_roots: Option<&[String]>,
    ) -> IgnoreMatcher;
}

/// Find nested repositories under a version-controlled project.
pub trait SourceRepositories {
    /// Return included repository names relative to the root, with trailing slashes.
    fn discover_embedded_repo_roots(&self, root: &Path, config: &ScanConfig) -> Vec<String>;

    /// Offer up to 100 ignored repositories that the project has yet to opt into.
    fn find_unindexed_ignored_repos(&self, root: &Path, config: &ScanConfig) -> Vec<String>;
}

/// Update the explicit list of ignored repositories to scan.
pub trait SourceSettingsWrite {
    /// Add distinct entries, returning their count. Reject malformed JSON without changing it.
    fn add_include_ignored_patterns(&mut self, root: &Path, patterns: &[String]) -> io::Result<usize>;
}

/// The read-only source surface an open project lends to its callers.
pub trait SourceAccess:
    SourceRead + SourceSettings + SourceLanguage + SourceDiscovery + SourceScope + SourceIgnore + SourceRepositories + Send + Sync
{
}

impl<T> SourceAccess for T where
    T: SourceRead
        + SourceSettings
        + SourceLanguage
        + SourceDiscovery
        + SourceScope
        + SourceIgnore
        + SourceRepositories
        + Send
        + Sync
{
}

/// Shared checks and fixtures for every source implementation.
#[cfg(feature = "contracts")]
pub mod contracts;
