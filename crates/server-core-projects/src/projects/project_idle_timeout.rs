//! The idle timeout of open projects.

use std::time::Duration;

/// Spec item 2: a project is closed after 10 minutes unused.
const DEFAULT_IDLE: Duration = Duration::from_secs(600);

/// The idle timeout for a raw `CCTING_PROJECT_IDLE_TIMEOUT_MS` value: unset, empty, not a number or negative
/// gives the default 10 minutes; a fraction is truncated to whole milliseconds; `0` is None, never close. As the
/// fork's `resolveProjectIdleTimeoutMs`.
pub fn project_idle_timeout(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw.and_then(|r| r.trim().parse::<f64>().ok()) else {
        return Some(DEFAULT_IDLE);
    };
    if !ms.is_finite() || ms < 0.0 {
        return Some(DEFAULT_IDLE);
    }
    let ms = ms.floor() as u64;
    (ms > 0).then(|| Duration::from_millis(ms))
}
