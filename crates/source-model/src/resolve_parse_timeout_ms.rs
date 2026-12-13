//! `resolve_parse_timeout_ms`: the base per-parse indexing timeout, from its environment override.

/// The base per-parse timeout for indexing, the fork's `DEFAULT_PARSE_TIMEOUT_MS`; `resolve_parse_budget_ms` scales
/// it up for large files.
const DEFAULT_PARSE_TIMEOUT_MS: u32 = 10_000;

/// The fork's `resolveParseTimeoutMs` (`src/extraction/parse-budget.ts`): the base timeout from the
/// `CCTING_PARSE_TIMEOUT_MS` value `env_val`. Slow storage (HDD, network folders) can need a larger budget. The
/// value is read as JavaScript's `Number(envVal)` reads it; a positive finite number gives its floor (so `0.5` gives
/// 0, as in the fork), saturated to `u32::MAX`; unset, empty, non-numeric, infinite, zero or negative gives 10 seconds.
pub fn resolve_parse_timeout_ms(env_val: Option<&str>) -> u32 {
    match env_val.filter(|v| !v.is_empty()).and_then(js_number) {
        // `as` saturates a float above `u32::MAX` to `u32::MAX`.
        Some(n) if n.is_finite() && n > 0.0 => n.floor() as u32,
        _ => DEFAULT_PARSE_TIMEOUT_MS,
    }
}

/// JavaScript's `Number(text)`, with `None` for its `NaN`: the text trimmed of JavaScript white space, then a `0x`,
/// `0o` or `0b` integer literal (no sign), or a decimal literal. Rust's float grammar is JavaScript's for finite
/// decimals; the words it also takes (`inf`, `nan`) are not finite, so the caller treats them as JavaScript's `NaN`.
/// An all-blank text is 0, as in JavaScript.
fn js_number(text: &str) -> Option<f64> {
    let trimmed = text.trim_matches(is_js_whitespace);
    if trimmed.is_empty() {
        return Some(0.0);
    }
    let prefix = trimmed.get(..2).map(str::to_ascii_lowercase);
    let radix = match prefix.as_deref() {
        Some("0x") => 16,
        Some("0o") => 8,
        Some("0b") => 2,
        _ => return trimmed.parse().ok(),
    };
    let digits = &trimmed[2..];
    if digits.is_empty() {
        return None;
    }
    digits.chars().try_fold(0.0, |acc: f64, c| {
        c.to_digit(radix).map(|d| acc * f64::from(radix) + f64::from(d))
    })
}

/// JavaScript's white space and line terminators: Rust's Unicode white space less U+0085, plus U+FEFF.
fn is_js_whitespace(c: char) -> bool {
    c == '\u{FEFF}' || (c.is_whitespace() && c != '\u{0085}')
}
