//! `FileBundle`: one file's rows, ready for the store's writer.

use crate::file_outcome::FileOutcome;
use shared_model::Edge;
use shared_model::ExtractionError;
use shared_model::FileRecord;
use shared_model::Node;
use shared_model::UnresolvedReference;

/// What `extract_one` gives for a file (the fork's per-file bundle for `storeFileBundle`): the rows to write in the
/// same transaction, and the errors and warnings the build reports.
#[derive(Debug, Clone, PartialEq)]
pub struct FileBundle {
    /// Root-relative, `/`-separated path.
    pub path: String,
    /// How extraction ended.
    pub outcome: FileOutcome,
    /// Nodes extracted.
    pub nodes: Vec<Node>,
    /// Edges extracted.
    pub edges: Vec<Edge>,
    /// References left for resolution.
    pub references: Vec<UnresolvedReference>,
    /// The file's record; `None` when the file is not stored at all (`Skipped`, `ReadError`).
    pub record: Option<FileRecord>,
    /// Every error and warning for this file, for `IndexResult::errors`. The record keeps the same ones, plus a
    /// `fallback_only` warning when the fallback walker read the file (`build_file_record`); that warning is not in
    /// `errors`. A `read_error` has no record.
    pub errors: Vec<ExtractionError>,
    /// The indexed text extraction read (`extract_one`), what sync's synthesis check reads before the file's rows
    /// are replaced; `None` when the file is not stored at all (`Skipped`, `ReadError`).
    pub text: Option<String>,
}
