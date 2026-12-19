use super::control_request::control_request;
use super::ControlFailure;
use ::builder::registry::{ProjectKind, RegisteredProject};
use serde_json::json;
use ::host_lock::fault_log::FaultLog;
use std::path::Path;

const REQUEST_ID: &str = "projectRegister";

const NOT_A_RECORD: &str = "the Ting server's answer is not a registration record";

pub fn request_project_register(
    state_dir: &Path,
    faults: &dyn FaultLog,
    root: &Path,
    base: &str,
    kind: ProjectKind,
    folder: Option<&str>,
) -> Result<RegisteredProject, ControlFailure> {
    let mut params = json!({"root": root, "base": base, "kind": kind});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = control_request(state_dir, faults, "ccting/projectRegister", REQUEST_ID, params, true)?;
    serde_json::from_value(result).map_err(|_| ControlFailure::Failed(NOT_A_RECORD.to_string()))
}
