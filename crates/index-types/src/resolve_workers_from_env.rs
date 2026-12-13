//! `resolve_workers_from_env`: the resolution worker count asked for in `CCTING_RESOLVE_WORKERS`, from the fork's
//! `ResolverPool.resolvePoolSize` (`4fdda779`, `src/resolution/resolver-pool.ts`:164-178, 209).

/// The fork's cap on an explicit worker count (resolver-pool.ts:176).
const MAX_WORKERS: usize = 16;

/// `CCTING_RESOLVE_WORKERS` read as JS `Number.parseInt(v, 10)` reads it: leading JS whitespace (Unicode
/// White_Space less U+0085, plus U+FEFF) skipped, an optional sign, then the leading ASCII digits; anything after
/// them is ignored. Unset, empty or without digits is `None` (automatic); zero or negative is `Some(0)`
/// (sequential); a positive count is at most 16. `env` reads one variable by name. A count past `usize` saturates by
/// its sign, where the fork's `parseInt` gives `Infinity` past f64 range and falls back to automatic.
pub(crate) fn resolve_workers_from_env(env: &dyn Fn(&str) -> Option<String>) -> Option<usize> {
    let value = env("CCTING_RESOLVE_WORKERS")?;
    let rest = value.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    let (negative, unsigned) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let digits = &unsigned[..unsigned.bytes().take_while(u8::is_ascii_digit).count()];
    if digits.is_empty() {
        return None;
    }
    // `digits` is non-empty ASCII digits, so the parse fails only on overflow.
    let count = digits.parse::<usize>().unwrap_or(usize::MAX);
    Some(if negative { 0 } else { count.min(MAX_WORKERS) })
}
