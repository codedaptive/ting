//! Direct non-signalling process-group observation, sharing the owning boundary's typed syscall facts.
use super::guard_probe_capture;

pub fn guard_probe_group_absent(pgid: u32) -> Result<bool, String> {
    guard_probe_capture(pgid, None).absent
}
