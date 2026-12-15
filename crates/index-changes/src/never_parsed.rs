//! `never_parsed`: whether a tracked file needs extraction even when its bytes match.

use shared_model::FileRecord;

/// True when any of `record`'s errors is a `parser_error` or a `kernel_cancelled`. A `parser_error` marks a
/// grammar-load failure, not a deterministic parse error (`4fdda779`, `src/extraction/grammars.ts`:911-913,
/// `hasGrammarLoadFailure`); a cancelled extraction is not deterministic either. Either way a later sync re-extracts
/// the file even when its bytes match.
pub fn never_parsed(record: &FileRecord) -> bool {
    record.errors.as_ref().is_some_and(|errors| {
        errors.iter().any(|error| matches!(error.code.as_deref(), Some("parser_error" | "kernel_cancelled")))
    })
}
