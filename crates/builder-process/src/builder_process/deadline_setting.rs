use std::time::Duration;

pub(super) fn deadline_setting(raw: Option<&str>, default: Duration) -> Duration {
    raw.and_then(|text| text.trim().parse::<u64>().ok())
        .filter(|ms| *ms > 0)
        .map_or(default, Duration::from_millis)
}
