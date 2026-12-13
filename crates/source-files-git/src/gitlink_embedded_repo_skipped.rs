//! `gitlink_embedded_repo_skipped`: whether a tracked gitlink's repo stays out of the index.

use ::shared::GitignoreRules;
use source_files_paths::normalize_path;
use source_files_ignore::DefaultIgnore;

/// The fork's `gitlinkEmbeddedRepoSkipped`. A gitlink is tracked, so `.gitignore` cannot untrack it, but it still
/// obeys the scope rules every other path does. Skipped when it sits in a built-in default-ignored place (an npm git
/// dependency; no opt-in revives it), or when the repo's own rules ignore its path and `include_ignored` does not opt
/// that path in. `rel_dir` is repo-relative with a trailing slash; `prefix` is the repo's path from the scan root,
/// so the opt-in matches the full scan-root-relative path; `repo_ignore` is the repo's `build_default_ignore`.
pub(crate) fn gitlink_embedded_repo_skipped(
    rel_dir: &str,
    prefix: &str,
    defaults: &DefaultIgnore,
    repo_ignore: &DefaultIgnore,
    include_ignored: Option<&GitignoreRules>,
) -> bool {
    if defaults.ignores(rel_dir) {
        return true;
    }
    if !repo_ignore.ignores(rel_dir) {
        return false;
    }
    !include_ignored.is_some_and(|rules| rules.ignores(&normalize_path(&format!("{prefix}{rel_dir}"))))
}
