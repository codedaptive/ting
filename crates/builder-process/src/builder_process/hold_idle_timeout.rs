use std::time::Duration;

pub(super) const HOLD_IDLE_ENV: &str = "CCTING_PROJECT_IDLE_TIMEOUT_MS";
const DEFAULT_IDLE: Duration = Duration::from_secs(600);

pub(super) fn hold_idle_timeout(raw: Option<&str>) -> Option<Duration> {
    let Some(ms) = raw.and_then(|r| r.trim().parse::<f64>().ok()) else {
        return Some(DEFAULT_IDLE);
    };
    if !ms.is_finite() || ms < 0.0 {
        return Some(DEFAULT_IDLE);
    }
    let ms = ms.floor() as u64;
    (ms > 0).then(|| Duration::from_millis(ms))
}
