//! `parse_debounce_env`: the watcher's debounce override.

use std::time::Duration;

/// Shortest accepted debounce: faster would mean a change set per keystroke.
const MIN_MS: f64 = 100.0;
/// Longest accepted debounce: longer and the watcher looks broken.
const MAX_MS: f64 = 60_000.0;

/// The fork's `parseDebounceEnv` over `CCTING_WATCH_DEBOUNCE_MS`: a whole number of milliseconds from 100 to
/// 60000, written as JavaScript's `Number` reads it in decimal (`500`, ` 500 `, `5e2`, `500.0`). Unset, empty,
/// non-numeric, fractional and out-of-range values give `None`, so the watcher's default applies: out of range is
/// a misconfiguration to ignore, not to cap, since capping a 0 or a typo would hide it. Never fails.
pub fn parse_debounce_env(raw: Option<&str>) -> Option<Duration> {
    let text = raw?.trim();
    if text.is_empty() {
        return None;
    }
    let n: f64 = text.parse().ok()?;
    if !n.is_finite() || n.fract() != 0.0 || !(MIN_MS..=MAX_MS).contains(&n) {
        return None;
    }
    Some(Duration::from_millis(n as u64))
}
