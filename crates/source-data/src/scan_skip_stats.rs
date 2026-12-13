//! `ScanSkipStats`: caller-owned counts of the paths discovery leaves out.

use std::collections::HashMap;

/// Caller-owned counts of the paths a scan leaves out: `unsupported_by_extension` for visible files rejected by
/// `is_source_file`, and `ignored_paths` for paths something ignores. Scans add to every field without resetting it.
///
/// Spec rule 46 splits the passed-over files by `is_code_file`, so `passed_over_code + passed_over_data` is the total
/// of `unsupported_by_extension`. Every ignored path, file or folder, counts as data whoever ignored it: the built-in
/// defaults, `.gitignore`, git's exclude files or the project's `exclude`. So each scan adds the same amount to
/// `ignored_data` and `ignored_paths`.
#[derive(Debug, Default)]
pub struct ScanSkipStats {
    /// Visible files rejected by `is_source_file`, after visibility and exclusion checks. Keys use lowercase Node
    /// `path.extname` suffixes, including the leading dot: `.env` contributes nothing, `.env.local` uses `.local`,
    /// and `notes.` uses `.`. Split into `passed_over_code` and `passed_over_data`.
    pub unsupported_by_extension: HashMap<String, usize>,
    /// The paths the scan leaves out because something ignores them: `.gitignore`, the built-in defaults, git's
    /// `info/exclude` and `core.excludesFile`, or the project's `exclude`. A folder matched as a folder counts once,
    /// with nothing below it counted. `.git`, index folders and broken symlinks never count, nor does a path the
    /// index holds after all (`include`, `include_ignored`). On a root git lists, the root repo's and each
    /// embedded repo's or submodule's ignored listing is read. Inside an embedded repo the walk also counts a path a
    /// root rule matches, while git counts what that repo's own rules match: the fork's split (fork
    /// index.ts:2005-2135 for the walk, :682-686 and :1155-1158 for git). All of them count in `ignored_data`.
    pub ignored_paths: usize,
    /// The files counted in `unsupported_by_extension` that are source files under rule 46 (`is_code_file`).
    pub passed_over_code: usize,
    /// The files counted in `unsupported_by_extension` that are data, config, markup or prose under rule 46.
    pub passed_over_data: usize,
    /// The paths counted in `ignored_paths`, all of them: rule 46 counts every ignored path as data.
    pub ignored_data: usize,
}
