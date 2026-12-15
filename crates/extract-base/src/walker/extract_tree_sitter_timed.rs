//! The grammar-driven walker stamped with the current time and timed: the one place a walk's Ok result is stamped and
//! timed, where the `CCTING_VALUE_REFS` switch is read from the environment, and where the walk's parse budget
//! base is taken from the environment, through `parse_timeout_ms`.

use crate::walker::extract_tree_sitter_with;
use ::shared_model::ExtractionResult;
use ::source_files_limits::parse_timeout_ms;
use crate::context::LanguageExtractor;
use extract_base_context::ExtractCancel;
use crate::control::KernelError;
use crate::markup::now_ms;
use std::time::Instant;

/// `extract_tree_sitter_with` with `updated_at` set to now, `value_refs` on unless `CCTING_VALUE_REFS` is `0`,
/// the parse budgeted from the base timeout `parse_timeout_ms()` (`CCTING_PARSE_TIMEOUT_MS`), and `duration_ms`
/// set to the walk's elapsed milliseconds when it returns a result, the timeout answer included. A cancel returns
/// `Err(KernelError::Cancelled)` as the walk does.
pub fn extract_tree_sitter_timed(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    let start = Instant::now();
    let mut result = extract_tree_sitter_with(
        path,
        source,
        extractor,
        cancel,
        now_ms(),
        std::env::var_os("CCTING_VALUE_REFS").is_none_or(|value| value != "0"),
        Some(parse_timeout_ms()),
    )?;
    result.duration_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok(result)
}
