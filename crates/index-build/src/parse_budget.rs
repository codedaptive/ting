//! `parse_budget`: how long one file's extraction may take before the cold build calls it late.

use std::time::Duration;

/// The fork's base per-parse budget, `DEFAULT_PARSE_TIMEOUT_MS` (`4fdda779`, `src/extraction/parse-pool.ts`:73).
const BASE_MS: u64 = 10_000;
/// The fork adds 10 s per whole 100,000 of the file's length (`resolveParseBudgetMs`, parse-pool.ts:140-143).
const STEP_LENGTH: u64 = 100_000;
const STEP_MS: u64 = 10_000;
/// The fork's cap on the scaled budget, `MAX_SCALED_PARSE_TIMEOUT_MS` (parse-pool.ts:75).
const CAP_MS: u64 = 20_000;

/// The fork's `resolveParseBudgetMs(DEFAULT_PARSE_TIMEOUT_MS, length)` for a file of `bytes` bytes: 10 s plus 10 s
/// per whole 100,000 bytes, at most 20 s. The fork measures the JS string length (UTF-16 units) where this counts
/// bytes: equal for ASCII, a longer budget for other text.
pub(crate) fn parse_budget(bytes: u64) -> Duration {
    Duration::from_millis((BASE_MS + (bytes / STEP_LENGTH).saturating_mul(STEP_MS)).min(CAP_MS))
}
