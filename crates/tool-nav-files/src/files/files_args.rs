//! `FilesArgs`: the arguments of one `files` call.

use super::files_format::FilesFormat;

/// The call's arguments as the fork's `handleFiles` reads them (`read_files_args`).
#[derive(Debug, Clone, PartialEq)]
pub struct FilesArgs {
    /// `path`: the directory to list, as given; `None` when absent or empty.
    pub path: Option<String>,
    /// `pattern`: the glob a path must match; `None` when absent or empty.
    pub pattern: Option<String>,
    /// `format`.
    pub format: FilesFormat,
    /// `includeMetadata`: false only when the call says `false`.
    pub include_metadata: bool,
    /// `maxDepth`, clamped to 1..=20; `None` for no limit. NaN (an argument JavaScript cannot read as a number)
    /// limits nothing, as in the fork, where every depth comparison with NaN is false.
    pub max_depth: Option<f64>,
}
