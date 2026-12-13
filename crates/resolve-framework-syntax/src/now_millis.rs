//! The one clock read for route nodes: each framework's `extract` calls it once and stamps every route node it makes
//! with that value, so the route builders below `extract` are functions of their arguments.

/// Milliseconds since the Unix epoch; 0 before the epoch or past `i64`.
pub fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or_default()
}
