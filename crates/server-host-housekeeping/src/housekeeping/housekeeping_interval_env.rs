//! The environment variable that sets the housekeeping interval.

/// `CCTING_HOUSEKEEPING_INTERVAL_MS`: milliseconds between the machine server's housekeeping passes; `0` runs
/// none (`housekeeping_interval` reads its value).
pub const HOUSEKEEPING_INTERVAL_ENV: &str = "CCTING_HOUSEKEEPING_INTERVAL_MS";
