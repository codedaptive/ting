//! `parse_units`: the walker's UTF-16 parse, stopped by the cancel token and, given a base timeout, by the file's
//! parse budget.

use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Severity;
use ::source_model::{parse_timeout_result, resolve_parse_budget_ms};
use ::tree_sitter::{ParseOptions, ParseState, Tree};
use extract_base_context::ExtractCancel;
use crate::control::KernelError;
use std::time::{Duration, Instant};

/// Parses `units`, stopped by `cancel` and, given a base timeout, by the file's parse budget. `Err(Cancelled)` once
/// `cancel` is set; `Ok(Err(answer))` for a parse that gave no tree: the timeout answer past the budget, else
/// "Parser returned null tree".
pub(super) fn parse_units(
    parser: &mut ::tree_sitter::Parser,
    units: &[u16],
    path: &str,
    cancel: &ExtractCancel,
    parse_timeout_ms: Option<u32>,
) -> Result<Result<Tree, ExtractionResult>, KernelError> {
    let budget_ms = parse_timeout_ms.map(|base| resolve_parse_budget_ms(base, units.len()));
    let deadline = budget_ms.map(|ms| Instant::now() + Duration::from_millis(u64::from(ms)));
    // The fork's `Date.now() > deadline`; with no budget the clock is never read.
    let past_deadline = || deadline.is_some_and(|deadline| Instant::now() > deadline);
    let mut progress = |_: &ParseState| cancel.is_set() || past_deadline();
    // The binding hands the callback a code-unit offset (it halves the C byte offset).
    let mut read = |offset: usize, _| units.get(offset..).unwrap_or(&[]);
    let options = ParseOptions::new().progress_callback(&mut progress);
    if let Some(tree) = parser.parse_utf16_le_with_options(&mut read, None, Some(options)) {
        return Ok(Ok(tree));
    }
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    Ok(Err(match budget_ms {
        // The walk's results carry no duration; the timed caller stamps the elapsed time.
        Some(budget_ms) if past_deadline() => ExtractionResult {
            duration_ms: 0.0,
            ..parse_timeout_result(path, budget_ms)
        },
        _ => failed(path, "Parser returned null tree"),
    }))
}

fn failed(path: &str, message: &str) -> ExtractionResult {
    ExtractionResult {
        errors: vec![ExtractionError {
            message: format!("Parse error: {message}"),
            file_path: Some(path.to_string()),
            line: None,
            column: None,
            severity: Severity::Error,
            code: Some("parse_error".into()),
        }],
        ..ExtractionResult::default()
    }
}
