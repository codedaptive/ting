//! The nested-repo check a CLI tool call passes before it is answered.

use crate::projects::OpenProjects;
use std::path::Path;

/// Whether a CLI command's start path is outside what its index root covers, for the commands that check it
/// (`blast`, `orphans`: a nested repository with no index of its own). The server asks it on every
/// `ccting/cliToolCall` once the index root is known to be initialized; `true` is answered as not initialized.
pub trait CliIndexGate: Send + Sync {
    /// True when `start` is not covered by the index at `index_root` for the tool `tool`, that index opened in the
    /// data folder the request names (`folder`, its raw `CCTING_DIR`; None when unset).
    fn uncovered(
        &self,
        tool: &str,
        start: &Path,
        index_root: &Path,
        folder: Option<&str>,
        projects: &OpenProjects,
    ) -> bool;
}
