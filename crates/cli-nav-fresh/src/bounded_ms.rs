//! `bounded_ms`: the digits-only millisecond setting rule (fork 4fdda779 checkpoint.ts:62-68, :81-87).

/// The trimmed value when it is all ASCII digits, capped at `ceiling` (a number too large for `u64` is past it);
/// unset, empty, negative, fractional or non-numeric is `default`.
pub(crate) fn bounded_ms(raw: Option<&str>, default: u64, ceiling: u64) -> u64 {
    let Some(text) = raw.map(str::trim) else {
        return default;
    };
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return default;
    }
    text.parse::<u64>().map_or(ceiling, |ms| ms.min(ceiling))
}
