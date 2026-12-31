//! `build_file_record`: the `FileRecord` the index stores for one extracted file.

use super::detect_generated_file;
use ::source_files::hash_content;
use ::source_files::SourceStat;
use ::shared::ExtractionError;
use ::shared::ExtractionResult;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Severity;

/// The fork's `buildFileRecord` (`src/extraction/index.ts`). `content` is the text that was extracted, from
/// `indexed_text` (so an oversize file's is its stamp); `stat` is from `read_bounded_source`; `indexed_at` is the
/// caller's clock in milliseconds since the epoch. The node count is the result's, before any store-time filtering;
/// errors are the result's, `None` when there are none, except that a `fallback_only` result always gets `Some`: its
/// errors followed by one `fallback_only` warning. `generated` is decided here, once, from the path and the content.
pub fn build_file_record(
    file_path: &str,
    content: &str,
    language: Language,
    stat: &SourceStat,
    result: &ExtractionResult,
    indexed_at: i64,
) -> FileRecord {
    FileRecord {
        path: file_path.to_string(),
        content_hash: hash_content(content),
        language,
        size: stat.size,
        modified_at: stat.modified_at,
        indexed_at,
        node_count: result.nodes.len() as u32,
        errors: if result.fallback_only {
            Some([result.errors.clone(), vec![fallback_only_warning(file_path)]].concat())
        } else {
            (!result.errors.is_empty()).then(|| result.errors.clone())
        },
        test_level: ::test_declarations::CommentForms::of(language.as_str())
            .and_then(|forms| ::test_declarations::declared_level(content, &forms)),
        generated: Some(detect_generated_file(file_path, content)),
        reads_env: crate::reads_env(content, language),
    }
}

/// The marker for a file only the fallback walker read. A `Warning`, not an `Error`: `shared::missing_symbols` counts
/// only `Severity::Error`, `parse_error` and `parser_error` entries, so the marker never by itself puts the file in an
/// index-health list, and a file with no nodes whose only entry is this one is not listed as needing a re-index.
fn fallback_only_warning(file_path: &str) -> ExtractionError {
    ExtractionError {
        message: "Read only by the fallback walker; the kernel deferred this file".to_string(),
        file_path: Some(file_path.to_string()),
        line: None,
        column: None,
        severity: Severity::Warning,
        code: Some("fallback_only".to_string()),
    }
}
