//! A duration for people.

/// `ms` as the fork's `formatDuration`: milliseconds under a second ("999ms"), seconds to one decimal under a
/// minute ("59.9s"), then whole minutes and rounded seconds ("1m 1s").
pub fn format_duration(ms: u64) -> String {
    if ms < 1_000 {
        return format!("{ms}ms");
    }
    let seconds = ms as f64 / 1_000.0;
    if seconds < 60.0 {
        return format!("{seconds:.1}s");
    }
    let minutes = ms / 60_000;
    let rest = (ms % 60_000) as f64 / 1_000.0;
    format!("{minutes}m {rest:.0}s")
}
