use super::FaultLogTarget;
use std::ffi::OsStr;
use std::path::Path;

pub fn fault_log_target(variable: Option<&OsStr>, state_dir: &Path) -> FaultLogTarget {
    match variable.map(Path::new) {
        Some(path) if path.is_absolute() => FaultLogTarget::Named(path.to_owned()),
        _ => FaultLogTarget::Own(state_dir.to_owned()),
    }
}
