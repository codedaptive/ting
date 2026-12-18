use std::time::Duration;

const DEFAULT_IDLE_EXIT: Duration = Duration::from_secs(60);

pub(super) fn idle_exit(raw: Option<&str>) -> Duration {
    raw.and_then(|text| text.trim().parse::<u64>().ok())
        .map_or(DEFAULT_IDLE_EXIT, Duration::from_millis)
}
