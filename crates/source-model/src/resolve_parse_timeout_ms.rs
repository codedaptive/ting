//! `resolve_parse_timeout_ms`: the base per-parse indexing timeout, from its environment override.

use shared_text::{parse_numeric_literal, trim_js_whitespace};

/// The base per-parse timeout for indexing, the fork's `DEFAULT_PARSE_TIMEOUT_MS`; `resolve_parse_budget_ms` scales
/// it up for large files.
const DEFAULT_PARSE_TIMEOUT_MS: u32 = 10_000;

/// The fork's `resolveParseTimeoutMs` (`src/extraction/parse-budget.ts`): the base timeout from the
/// `CCTING_PARSE_TIMEOUT_MS` value `env_val`. Slow storage (HDD, network folders) can need a larger budget. The
/// value is read as JavaScript's `Number(envVal)` reads it; a positive finite number gives its floor (so `0.5` gives
/// 0, as in the fork), saturated to `u32::MAX`; unset, empty, non-numeric, infinite, zero or negative gives 10 seconds.
pub fn resolve_parse_timeout_ms(env_val: Option<&str>) -> u32 {
    match env_val.map(trim_js_whitespace).and_then(parse_numeric_literal) {
        // `as` saturates a float above `u32::MAX` to `u32::MAX`.
        Some(n) if n.is_finite() && n > 0.0 => n.floor() as u32,
        _ => DEFAULT_PARSE_TIMEOUT_MS,
    }
}
