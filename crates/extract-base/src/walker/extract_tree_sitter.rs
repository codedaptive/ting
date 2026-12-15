//! The grammar-driven walker under a cancel token no caller holds.

use crate::walker::extract_tree_sitter_timed;
use ::shared_model::{ExtractionError, ExtractionResult, Severity};
use crate::context::LanguageExtractor;
use extract_base_context::ExtractCancel;
use crate::control::KernelError;
use std::time::Instant;

/// `extract_tree_sitter_timed` under a token no caller holds, so only a language hook can set it (through
/// `ctx.cancel`). When one does, the result is a parse error: no nodes, and one `parse_error` error naming the file
/// with the message "Parse error: extraction cancelled". A cancel does not panic.
pub fn extract_tree_sitter(path: &str, source: &str, extractor: &dyn LanguageExtractor) -> ExtractionResult {
    let start = Instant::now();
    extract_tree_sitter_timed(path, source, extractor, &ExtractCancel::new()).unwrap_or_else(|err| cancelled(path, &err, start))
}

fn cancelled(path: &str, err: &KernelError, start: Instant) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("Parse error: {err}"),
            file_path: Some(path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }],
        duration_ms: start.elapsed().as_secs_f64() * 1000.0,
        ..ExtractionResult::default()
    }
}
