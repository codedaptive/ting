//! Decide which attempt answered: accept a retry only when attempt one ended at the
//! supplied cap and neither stand-in's SIGTERM record shows it was signalled.
use std::path::Path;

/// Return 2 only for two trace records with the first capped timeout, a non-timeout second, and no TERM records;
/// otherwise return 1. The caller checks the trace length and diagnostic against this classification.
pub(super) fn answered_attempt(trace: &str, state: &Path, cap_ms: u64) -> u32 {
    let mut lines = trace.lines();
    let (Some(first), Some(second), None) = (lines.next(), lines.next(), lines.next()) else {
        return 1;
    };
    if [
        "kind=timeout",
        &format!("cap_ms={cap_ms}"),
        "code=ETIMEDOUT",
        "signal=SIGKILL",
    ]
    .iter()
    .any(|required| !first.split_whitespace().any(|token| token == *required))
    {
        return 1;
    }
    if second.split_whitespace().any(|token| token == "kind=timeout")
        || state.join("server.term").exists()
        || state.join("builder.term").exists()
    {
        return 1;
    }
    2
}
