//! Milliseconds as the seconds text the Done 4 verdict prints.

/// `<s>.<mmm>`: 87610 -> `87.610`, 5 -> `0.005`.
pub fn seconds_text(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}
