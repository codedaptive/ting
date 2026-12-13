//! `resolve_fresh_timeout_ms`: the fresh wait's bound from `CCTING_FRESH_TIMEOUT_MS` (fork 4fdda779
//! checkpoint.ts:61-68).

/// The bound when the value is unset or not a plain non-negative integer.
const DEFAULT_FRESH_TIMEOUT_MS: u64 = 30_000;
/// The largest bound a caller can set: ten minutes.
const MAX_FRESH_TIMEOUT_MS: u64 = 600_000;

/// The trimmed value when it is all ASCII digits, capped at 600000; anything else (unset, empty, negative,
/// fractional, non-numeric) is 30000, never clamped.
pub fn resolve_fresh_timeout_ms(raw: Option<&str>) -> u64 {
    let Some(text) =
        raw.map(str::trim).filter(|text| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
    else {
        return DEFAULT_FRESH_TIMEOUT_MS;
    };
    // All digits, so the parse fails only when the value overflows u64: past the cap either way.
    text.parse::<u64>().map_or(MAX_FRESH_TIMEOUT_MS, |ms| ms.min(MAX_FRESH_TIMEOUT_MS))
}
