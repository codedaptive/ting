//! `IndexProgress`: one progress report from a cold build.

use crate::index_phase::IndexPhase;

/// What `index_repo` hands its progress callback (the fork's `IndexProgress`). Reports come from the thread that
/// called `index_repo`, in order. A pulse is a report the build makes from the search rebuild's file reads (as they
/// are read) and the sidecar's progress reports (while it waits for the rebuild's thread): the build is still working and the report counts nothing; its `total` and `current` are 0, its
/// `current_file` `None`, and its phase the phase of the last report before it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexProgress {
    /// The step this report is about.
    pub phase: IndexPhase,
    /// How far the step is: files, references or synthesis steps done so far. During `Parsing`, the files handed
    /// over so far, which a report on a file that arrived out of order or a file past its budget repeats.
    pub current: usize,
    /// How many files, references or synthesis steps the step has in all; 0 while scanning, when it is not known
    /// yet, and 0 in a pulse.
    pub total: usize,
    /// The accepted file just found during `Scanning`; during `Parsing`, the file just handed over, or a file that
    /// arrived out of order, or the file past its budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_file: Option<String>,
}
