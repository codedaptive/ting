//! Read the base indexing parse timeout from the environment.

use source_model::resolve_parse_timeout_ms;

/// The base per-parse timeout from the `CCTING_PARSE_TIMEOUT_MS` environment variable, through
/// `resolve_parse_timeout_ms`; a value that is not UTF-8 counts as unset. This is the one place the lane reads the
/// variable. The fork reads it inside `indexParseBudgetMs`; callers here compute that budget as
/// `resolve_parse_budget_ms(parse_timeout_ms(), utf16_len)`.
pub fn parse_timeout_ms() -> u32 {
    resolve_parse_timeout_ms(std::env::var("CCTING_PARSE_TIMEOUT_MS").ok().as_deref())
}
