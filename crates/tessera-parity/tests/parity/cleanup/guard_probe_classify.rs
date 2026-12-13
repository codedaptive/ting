//! Classifies a failed group probe without treating an unspecified error as kernel evidence.
pub fn guard_probe_classify(errno: Option<i32>) -> Result<bool, String> {
    match errno {
        Some(libc::ESRCH) => Ok(true),
        other => Err(format!("group probe absence is unknown: errno={other:?}")),
    }
}
