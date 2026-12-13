//! `would_index_all`: for each path, whether discovery would index it under a root, and for a no, why.
//! Tested by the integration tests in tests/would_index.rs (real folders, so no sibling unit test).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::listed_under_other_case::listed_under_other_case;
use source_files_ignore::optional_rules;
use source_files_paths::root_relative_path;
use crate::scan_directory_with_options::scan_directory_with_options;
use crate::index_answer::IndexAnswer;
use source_files_paths::ScanConfig;
use source_files_language::is_source_file;

/// One answer per path, in order. `Indexed` when `scan_directory_with_options(root, config, ..)` lists the path, or,
/// on a case-insensitive volume, when the path is an existing file the scan lists under another spelling (`SRC/A.rs`
/// for `src/a.rs`; the index holds it under the listing's spelling). The answer is membership in that scan's listing:
/// the mode follows the scan (git's listing, or the walk where git does not list the root), and the two modes'
/// differences are kept, e.g. a tracked file under a nested `.gitignore` is indexed on a git root and not on a walk
/// root. On a git root the listing holds the tracked paths whatever the disk holds, so a tracked path answers
/// `Indexed` even with no file on disk.
///
/// A path is root-relative (`/` or `\`, with `.` and `..` resolved) or absolute under `root`,
/// spelled with the raw `root` or with an ancestor that names the same folder (macOS `/var`, `/private/var`).
/// Cost: one scan per call unless every path is `OutsideRoot`; nothing is cached past the call. Callers pass the
/// project's `config` from `load_scan_config(root)`.
///
/// For a no, the reason: `OutsideRoot` before the scan; then, for a path the scan does not list, `Missing` or
/// `NotAFile` from its metadata (a skip-worktree or sparse entry missing from disk is not listed, so it answers
/// `Missing`), then `Excluded` when `exclude` matches, `NotSource` when `is_source_file` rejects it, else `Ignored`.
/// A deleted file's other case spelling answers `Missing`: the case-folded match needs the file. The yes or no is
/// the scan's, apart from the case-folded match; the exclude, source-file and default checks only name the reason.
pub fn would_index_all<P: AsRef<Path>>(root: &Path, paths: &[P], config: &ScanConfig) -> Vec<IndexAnswer> {
    let candidates: Vec<Result<String, IndexAnswer>> =
        paths.iter().map(|path| candidate(root, path.as_ref())).collect();
    let listed: HashSet<String> = if candidates.iter().any(Result::is_ok) {
        scan_directory_with_options(root, config, None, None).into_iter().collect()
    } else {
        HashSet::new()
    };
    let exclude = optional_rules(&config.exclude);
    candidates
        .into_iter()
        .map(|candidate| match candidate {
            Err(answer) => answer,
            Ok(rel) if listed.contains(&rel) => IndexAnswer::Indexed,
            Ok(rel) => match unlisted_file(root, &rel) {
                Some(answer) => answer,
                None if listed_under_other_case(root, &rel, &listed) => IndexAnswer::Indexed,
                None if exclude.as_ref().is_some_and(|rules| rules.ignores(&rel)) => IndexAnswer::Excluded,
                None if !is_source_file(&rel, Some(&config.overrides), Some(root)) => IndexAnswer::NotSource,
                None => IndexAnswer::Ignored,
            },
        })
        .collect()
}

/// The root-relative path of `path`, or `OutsideRoot` when it is not under `root`.
fn candidate(root: &Path, path: &Path) -> Result<String, IndexAnswer> {
    root_relative_path(root, path).ok_or(IndexAnswer::OutsideRoot)
}

/// For a path the scan does not list: `Missing` or `NotAFile` from its metadata, or `None` for an existing file. The
/// metadata follows symlinks, as the walk does.
fn unlisted_file(root: &Path, rel: &str) -> Option<IndexAnswer> {
    match fs::metadata(root.join(rel)) {
        Err(_) => Some(IndexAnswer::Missing),
        Ok(meta) if !meta.is_file() => Some(IndexAnswer::NotAFile),
        Ok(_) => None,
    }
}
