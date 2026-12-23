use super::{WatchGate, WatchProbe};

pub fn watch_gate_of(probe: &WatchProbe) -> Result<WatchGate, String> {
    match probe.var("CCTING_WATCH").as_deref() {
        None | Some("" | "auto") => Ok(WatchGate::Auto),
        Some("filesystem") => Ok(WatchGate::Filesystem),
        Some("vcs") => Ok(WatchGate::Vcs),
        Some(other) => Err(other.to_owned()),
    }
}
