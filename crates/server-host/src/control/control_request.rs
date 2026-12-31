use super::control_request_with_progress::control_request_with_progress;
use super::ControlFailure;
use serde_json::Value;
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

pub(super) fn control_request(
    state_dir: &Path,
    faults: &dyn FaultLog,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
) -> Result<Value, ControlFailure> {
    control_request_with_progress(state_dir, faults, method, id, params, print_notices, &mut |_| {})
}
