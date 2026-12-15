//! `result_outcome`: classify a returned extraction result for the file counts.

use crate::file_outcome::FileOutcome;
use shared_model::ExtractionResult;
use shared_model::Language;
use shared_model::Severity;

/// The fork's result precedence (`4fdda779`, `src/extraction/index.ts:2702-2720`), using its file-level language and
/// grammar-load-failure tests (`src/extraction/grammars.ts:841-843, 911-913`). Classification does not change the result
/// stored for the file; unlike the fork's grammar-unavailable path, a `parser_error` result is recorded. It classifies
/// a returned result; `count_bundle` also applies it to an oversize file's nodeless result.
pub(super) fn result_outcome(language: Language, result: &ExtractionResult) -> FileOutcome {
    if result.errors.iter().any(|error| error.code.as_deref() == Some("parser_error")) {
        return FileOutcome::Errored;
    }
    if !result.nodes.is_empty() {
        return FileOutcome::Indexed;
    }
    if result.errors.iter().any(|error| error.severity == Severity::Error) {
        return FileOutcome::Errored;
    }
    if shared_model::FILE_LEVEL_LANGUAGES.contains(&language) {
        return FileOutcome::Indexed;
    }
    FileOutcome::Empty
}
