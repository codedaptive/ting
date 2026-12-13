//! `scan_directory_with_options`: source discovery with synchronous progress and unsupported-file counts.

use std::path::Path;

use crate::git_visible_files::git_visible_files;
use source_files_walk::scan_directory_walk;
use source_files_walk::tally_skip;
use source_files_paths::ScanConfig;
use source_files_walk::ScanSkipStats;
use source_files_language::is_source_file;
use shared::git::default_vcs;

/// The same discovery as `scan_directory`, with optional synchronous progress and caller-owned skip counts.
/// Progress runs immediately on acceptance with a count starting at one for each invocation and a root-relative,
/// `/`-separated path. It follows git's first-seen listing order or the fallback's unsorted `read_dir` walk order.
/// `stats` gets two counts, each added to what it holds (`ScanSkipStats` says more):
/// `unsupported_by_extension`, the visible files rejected by `is_source_file` with a nonempty `path.extname` (ignored
/// or excluded files do not contribute), split into `passed_over_code` and `passed_over_data`, and `ignored_paths`, the
/// paths left out because something ignores or excludes them, a folder matched whole counting once, all of them
/// counted in `ignored_data`. On a root git lists, the walk's count is matched, embedded repos and submodules
/// included (each repo's ignored listing is read), except inside an embedded repo: the walk also counts a path a root
/// rule matches, and git applies that repo's own `info/exclude` and the `core.excludesFile` git resolves there (the
/// walk reads the root's, the same file unless that repo sets its own). This split is the fork's (fork
/// index.ts:2005-2135 for the walk, :682-686 and :1155-1158 for git).
/// To match the fork's loop boundary, the fallback's final `include` union adds no progress events or counts;
/// a file accepted during the walk is still reported there. Git-side includes are part of the acceptance loop.
pub fn scan_directory_with_options(
    root: &Path,
    config: &ScanConfig,
    mut on_progress: Option<&mut dyn FnMut(usize, &str)>,
    mut stats: Option<&mut ScanSkipStats>,
) -> Vec<String> {
    let vcs = default_vcs();
    let Some(visible) = git_visible_files(&vcs, root, config, stats.as_deref_mut()) else {
        return scan_directory_walk(&vcs, root, config, on_progress, stats);
    };
    let mut files = Vec::new();
    for file in visible {
        if !is_source_file(&file, Some(&config.overrides), Some(root)) {
            tally_skip(stats.as_deref_mut(), &file);
            continue;
        }
        files.push(file);
        if let Some(progress) = on_progress.as_deref_mut() {
            progress(files.len(), &files[files.len() - 1]);
        }
    }
    files
}
