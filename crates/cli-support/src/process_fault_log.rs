use ::server_core::fault_log::{fault_log_target, FaultLog, FileFaultLog};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

pub fn process_fault_log(variable: Option<&str>, state_dir: &Path) -> Arc<dyn FaultLog> {
    let target = fault_log_target(variable.map(OsStr::new), state_dir);
    Arc::new(FileFaultLog::new(target, env!("CARGO_PKG_VERSION")))
}
