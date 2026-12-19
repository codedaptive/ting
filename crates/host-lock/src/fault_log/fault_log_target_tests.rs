// codechi:test zut
use super::{FaultLogTarget, fault_log_target};
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn only_absolute_paths_select_a_named_log() {
    let state = Path::new("state");
    let absolute = if cfg!(windows) { r"C:\logs\shared" } else { "/logs/shared" };
    for (variable, expected) in [
        (None, FaultLogTarget::Own(state.into())),
        (Some("logs/shared"), FaultLogTarget::Own(state.into())),
        (Some(""), FaultLogTarget::Own(state.into())),
        (Some(absolute), FaultLogTarget::Named(absolute.into())),
    ] {
        assert_eq!(fault_log_target(variable.map(OsStr::new), state), expected, "{variable:?}");
    }
}
