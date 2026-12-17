//! Build a bundle with a file record.

use crate::file_bundle::FileBundle;
use crate::file_outcome::FileOutcome;
use crate::build_file_record::build_file_record;
use ::source_data::SourceStat;
use shared_model::{ExtractionResult, Language};

/// Fill missing reference file paths and languages from the file. The bundle's `text` is left `None`: `extract_one`
/// fills it.
pub(super) fn recorded_bundle(
    file_path: &str,
    text: &str,
    language: Language,
    stat: &SourceStat,
    outcome: FileOutcome,
    result: ExtractionResult,
    indexed_at: i64,
) -> FileBundle {
    let record = build_file_record(file_path, text, language, stat, &result, indexed_at);
    let mut nodes = result.nodes;
    for node in &mut nodes {
        node.updated_at = indexed_at;
    }
    // The fork's `filePath: ref.filePath ?? filePath, language: ref.language ?? language`: the store writes `''` and
    // `'unknown'` for a reference without them, and resolution then reads it as cross-language.
    let mut references = result.unresolved_references;
    for reference in &mut references {
        reference
            .file_path
            .get_or_insert_with(|| file_path.to_string());
        reference.language.get_or_insert(language);
    }
    FileBundle {
        path: file_path.to_string(),
        outcome,
        nodes,
        edges: result.edges,
        references,
        record: Some(record),
        errors: result.errors,
        // `extract_one` moves its text in after this borrow of it.
        text: None,
    }
}
