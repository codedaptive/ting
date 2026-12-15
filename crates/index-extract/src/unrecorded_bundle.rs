//! Build a bundle without a file record.

use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use shared_model::ExtractionError;

pub(super) fn unrecorded_bundle(
    file_path: &str,
    outcome: FileOutcome,
    errors: Vec<ExtractionError>,
) -> FileBundle {
    FileBundle {
        path: file_path.to_string(),
        outcome,
        nodes: Vec::new(),
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors,
        text: None,
    }
}
