//! JavaScript's exclusive end index for `slice(0, end)`.

/// Truncates toward zero, then clamps a positive index or counts back from the end.
pub fn js_slice_end(len: usize, end: f64) -> usize {
    let end = end.trunc();
    if end.is_nan() || end == 0.0 {
        return 0;
    }
    if end < 0.0 {
        return len.saturating_sub((-end).to_string().parse::<usize>().unwrap_or(usize::MAX));
    }
    len.min(end.to_string().parse::<usize>().unwrap_or(usize::MAX))
}
