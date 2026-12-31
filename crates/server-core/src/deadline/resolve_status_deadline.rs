use std::time::Duration;

pub fn resolve_status_deadline(value: Option<&str>) -> Duration {
    Duration::from_millis(value.and_then(|ms| ms.parse().ok()).unwrap_or(2000))
}
