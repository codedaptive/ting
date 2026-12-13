//! `missing_symbols`: which `IndexHealth` list an indexed file belongs to; `None`: in neither IndexHealth list.

use super::extraction_error::ExtractionError;
use super::file_level_languages::FILE_LEVEL_LANGUAGES;
use super::file_record::FileRecord;
use super::severity::Severity;

/// The `IndexHealth` list a file belongs to: `needs_reindex` or `parse_errors`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingSymbols {
    /// `IndexHealth::needs_reindex`: stored while its grammar could not load, or stored with no nodes and an empty
    /// errors list (`errors` `None` or `[]`), unless a file-level language.
    NeedsReindex,
    /// `IndexHealth::parse_errors`: a `parse_error` entry, with or without nodes; with no nodes, any error-severity
    /// entry. Never a file-level language with no nodes.
    ParseErrors,
}

/// The per-file rule of the fork's `getIndexHealth` (`4fdda779`, `src/index.ts`:2992-3013): the files index health
/// counts as failed to parse, whose symbols are missing. A file with a `parser_error`, stored while its grammar could
/// not load (`src/extraction/grammars.ts`:911-913, `hasGrammarLoadFailure`), needs a re-index whatever its node
/// count. A file with no nodes is skipped when its language is file-level only. Otherwise, by the fork's
/// rule (`4fdda779`, `src/index.ts`:3000-3006), it has parse errors when any error is at `Severity::Error` or has the
/// `parse_error` code, so a `kernel_cancelled` row, stored at `Severity::Error`, counts as a parse error; a file with
/// no nodes and an empty errors list (`errors` `None` or `[]`) needs a re-index. A file with nodes has parse errors
/// when one is a `parse_error`, so `ParseErrors` also holds files that have nodes. `None`: in neither IndexHealth
/// list.
pub fn missing_symbols(file: &FileRecord) -> Option<MissingSymbols> {
    let is_parse_error = |error: &ExtractionError| error.code.as_deref() == Some("parse_error");
    let errors = file.errors.as_deref().unwrap_or_default();
    if errors.iter().any(|error| error.code.as_deref() == Some("parser_error")) {
        return Some(MissingSymbols::NeedsReindex);
    }
    if file.node_count == 0 {
        if FILE_LEVEL_LANGUAGES.contains(&file.language) {
            return None;
        }
        if errors.is_empty() {
            return Some(MissingSymbols::NeedsReindex);
        }
        return errors
            .iter()
            .any(|error| error.severity == Severity::Error || is_parse_error(error))
            .then_some(MissingSymbols::ParseErrors);
    }
    errors.iter().any(is_parse_error).then_some(MissingSymbols::ParseErrors)
}
